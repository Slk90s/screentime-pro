//!
//! screenshot/pin.rs — 贴图钉住（v1.3.0 · P7-M5 / P7-A2，口径①：钉住桌面）。
//!
//! 目标：截图确认前可把合成图「钉」在屏幕上（无边框、置顶、可拖拽、可关闭，可多张），
//! **不写入截图历史、不落库、不写剪贴板**，因此不影响导出 / 备份 JSON / 历史 FIFO。
//!
//! 架构（对齐截图遮罩窗与悬浮条既有模式）：
//!   - 每张贴图一个动态创建的 webview 窗口，label = `pin-{id}`，复用同一份 index.html，
//!     前端 `App.vue` 按 label 前缀分流到 `PinWindow.vue`；能力集见 `capabilities/pin.json`（`windows: ["pin-*"]`）。
//!   - 载荷（data URL + 逻辑尺寸）存在 `PinState.payloads`，窗口建好后 `emit_to(label, "pin-ready")`，
//!     同时前端 onMounted「先 listen 再 take」主动 `take_pin_ready` 兜底 —— 首帧事件丢失也不丢图
//!     （与 `take_capture_ready` 同款防丢模式）。
//!   - 上限 [`MAX_PINS`]（默认 8）：登记新贴图时淘汰最旧 label，由本模块负责关闭其窗口。
//!   - 位置：前端传选区在遮罩窗内的逻辑坐标（CSS px）；本模块用遮罩窗 `outer_position` + `scale_factor`
//!     换算成物理目标矩形，再经 `window_bounds` 判定：不在任何显示器可见区时回落到主屏右上角。
//!     ⚠️ 全程**物理像素**做屏内判定，最后按目标所在显示器的 `scale_factor` 转回逻辑坐标交给建窗 API，
//!     多屏混合 DPI 下才不会偏移/缩放错。
//!   - 关闭：Esc / 双击 / 悬停关闭按钮 → 前端调 `close_pin_window`（仅允许 `pin-` 前缀，防误关主窗）。
//!
//! 修改历史：
//!   - 2026-12-28 @v1.3.0: 新增 - P7-A2 贴图钉住：`PinState`（id 分配 / 载荷 / 上限淘汰）+
//!     3 条 IPC（`create_pin_window` / `take_pin_ready` / `close_pin_window`）+ 坐标换算与屏外回落 +
//!     单测（分配 / 上限 / 一次性载荷 / 几何与回落）。

use crate::window_bounds::{self, Rect};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// 同时存在的贴图上限（超出先关最旧；与 P7-PLAN §2.5 一致）
pub const MAX_PINS: usize = 8;
/// 屏外回落时与主屏右上角保留的物理像素边距（对齐悬浮条 24px 习惯）
const FALLBACK_MARGIN: i32 = 24;
/// 贴图逻辑尺寸的安全上限（防异常输入把窗口撑到离谱大小）
const MAX_DIM: f64 = 8192.0;

/// 一张贴图的载荷（前端 `take_pin_ready` 取走后渲染 `<img>`）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PinPayload {
    /// `data:image/png;base64,...`（后端已补齐前缀）
    pub data_url: String,
    /// 逻辑宽高（CSS px，= 截图选区逻辑尺寸）
    pub width: f64,
    pub height: f64,
}

/// 贴图全局运行态（放 `AppState.pin`）。
#[derive(Default)]
pub struct PinState {
    next_id: AtomicU32,
    payloads: Mutex<HashMap<String, PinPayload>>,
    /// 创建顺序（最旧在前，用于超出上限时淘汰）
    order: Mutex<VecDeque<String>>,
}

impl PinState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分配下一个贴图序号（从 1 起严格递增）。
    pub fn next_id(&self) -> u32 {
        self.next_id.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// 登记载荷与顺序；超过 [`MAX_PINS`] 时淘汰最旧的 label 并返回（调用方负责关窗）。
    pub fn register(&self, label: String, payload: PinPayload) -> Vec<String> {
        let mut order = self.order.lock().unwrap_or_else(|e| e.into_inner());
        let mut payloads = self.payloads.lock().unwrap_or_else(|e| e.into_inner());
        payloads.insert(label.clone(), payload);
        order.push_back(label);
        let mut evicted = Vec::new();
        while order.len() > MAX_PINS {
            if let Some(old) = order.pop_front() {
                payloads.remove(&old);
                evicted.push(old);
            }
        }
        evicted
    }

    /// 一次性取走某张贴图的载荷（取走即清空，重复调用返回 `None`）。
    pub fn take_payload(&self, label: &str) -> Option<PinPayload> {
        self.payloads
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(label)
    }

    /// 清理某张贴图的登记（关窗 / 建窗失败回滚共用）。返回它此前是否存在。
    pub fn remove(&self, label: &str) -> bool {
        let mut order = self.order.lock().unwrap_or_else(|e| e.into_inner());
        let mut payloads = self.payloads.lock().unwrap_or_else(|e| e.into_inner());
        let before = order.len();
        order.retain(|l| l != label);
        let had_payload = payloads.remove(label).is_some();
        had_payload || order.len() != before
    }
}

/// 尺寸消毒：非有限 / 小于 1 → 1；上限 [`MAX_DIM`]。
fn sanitize_dim(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(1.0, MAX_DIM)
    } else {
        1.0
    }
}

/// 选区（相对遮罩窗的逻辑坐标）→ 屏幕物理目标矩形（加上遮罩窗物理原点）。
pub fn target_rect(origin_phys: (i32, i32), scale: f64, x: f64, y: f64, w: f64, h: f64) -> Rect {
    let s = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let dx = if x.is_finite() { (x * s).round() as i32 } else { 0 };
    let dy = if y.is_finite() { (y * s).round() as i32 } else { 0 };
    Rect::new(
        origin_phys.0.saturating_add(dx),
        origin_phys.1.saturating_add(dy),
        sanitize_dim((w * s).round()).max(1.0) as i32,
        sanitize_dim((h * s).round()).max(1.0) as i32,
    )
}

/// 纯逻辑：目标矩形不在任何显示器可见区（两轴各 1/3 重叠）时回落到主屏右上角；
/// 在可见区时保持原位（`window_bounds::offscreen_target` 已覆盖该口径，这里只补齐默认值）。
pub fn resolve_pin_position(win: Rect, monitors: &[Rect], primary: Rect) -> (i32, i32) {
    window_bounds::offscreen_target(win, monitors, primary, FALLBACK_MARGIN)
        .unwrap_or((win.x, win.y))
}

/// 计算贴图窗的**逻辑**几何：`(x, y, w, h)`（供 `WebviewWindowBuilder::position/inner_size`）。
///
/// 步骤：遮罩窗物理原点 + 选区逻辑坐标 × 遮罩窗 scale → 物理目标矩形 → 屏外回落 →
/// 按目标所在显示器的 scale 从物理转回逻辑。拿不到显示器信息时不做回落（与 `window_bounds` 同口径）。
fn compute_pin_geometry(app: &AppHandle, x: f64, y: f64, width: f64, height: f64) -> (f64, f64, f64, f64) {
    let w = sanitize_dim(width);
    let h = sanitize_dim(height);
    let capture = app.get_webview_window(crate::screenshot::CAPTURE_WINDOW_LABEL);
    let (origin, scale) = match &capture {
        Some(cap) => {
            let pos = cap.outer_position().map(|p| (p.x, p.y)).unwrap_or((0, 0));
            let sc = cap
                .scale_factor()
                .ok()
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or(1.0);
            (pos, sc)
        }
        None => ((0, 0), 1.0),
    };
    let rect = target_rect(origin, scale, x, y, w, h);

    // 显示器枚举：优先遮罩窗，其次主窗（拿不到任何屏幕信息则保持原位）
    let raw_win = capture.or_else(|| app.get_webview_window("main"));
    let mut raw_monitors: Vec<tauri::Monitor> = Vec::new();
    if let Some(win) = &raw_win {
        if let Ok(list) = win.available_monitors() {
            raw_monitors = list;
        }
        if raw_monitors.is_empty() {
            if let Some(m) = win
                .primary_monitor()
                .ok()
                .flatten()
                .or_else(|| win.current_monitor().ok().flatten())
            {
                raw_monitors.push(m);
            }
        }
    }
    let to_rect = |m: &tauri::Monitor| {
        let p = m.position();
        let s = m.size();
        Rect::new(p.x, p.y, s.width as i32, s.height as i32)
    };
    let rects: Vec<Rect> = raw_monitors.iter().map(to_rect).collect();
    let primary_rect = raw_win
        .as_ref()
        .and_then(|win| window_bounds::primary_rect(win, &rects).ok());
    let (fx, fy) = match (rects.is_empty(), primary_rect) {
        (false, Some(primary)) => resolve_pin_position(rect, &rects, primary),
        _ => (rect.x, rect.y),
    };

    // 目标所在显示器的 scale（多屏混合 DPI 时可能与遮罩窗不同）→ 物理转回逻辑
    let target_scale = raw_monitors
        .iter()
        .find(|m| {
            let r = to_rect(m);
            fx >= r.x && fx < r.x.saturating_add(r.w) && fy >= r.y && fy < r.y.saturating_add(r.h)
        })
        .map(|m| m.scale_factor())
        .filter(|s| s.is_finite() && *s > 0.0)
        .unwrap_or(scale);
    let lw = (rect.w as f64 / target_scale).max(1.0);
    let lh = (rect.h as f64 / target_scale).max(1.0);
    (
        fx as f64 / target_scale,
        fy as f64 / target_scale,
        lw,
        lh,
    )
}

// ===== IPC 命令（v1.3.0 · P7-A2，+3）=====

/// 创建一张贴图窗口：存载荷 → 超限关最旧 → 建无边框置顶窗 → 发 `pin-ready`（前端另有 take 兜底）。
///
/// 🔴 v1.3.3（2026-12-28 二次实机修复）**必须保持 async**。真机证据链：
/// Windows 上贴图卡死而 macOS 不卡、卡死时日志连入口都没有但后端采样/提醒线程全活
/// ——Tauri 2 的**同步命令在主线程执行**，主线程同步 `build()` 要等 WebView2 控制器
/// 创建回调，而该回调需要主线程消息循环泵消息 → 自己堵死自己（死锁）；
/// macOS 的 NSWindow 是同步创建、无需等回调，故不卡。
/// v1.3.2 撤独立数据目录只是拆掉了排障路上的第一层混淆（WebView2 同进程单浏览器
/// 实例限制是真实存在的，但不是本卡死的主因）。async 命令跑在 async runtime 线程，
/// `build()` 从非主线程调用时内部 dispatch 到主线程事件循环排队处理，不会死锁。
/// ⚠️ 后续若有人在 Windows 上新增「动态建 webview 窗」的命令，一律 async。
#[tauri::command]
pub async fn create_pin_window(
    app: AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
    png_base64: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<String, String> {
    tracing::info!(action = "create_pin_window_enter");
    let b64 = png_base64.trim();
    if b64.is_empty() {
        return Err("贴图数据为空".into());
    }
    // 前端通常给 data URL；纯 base64 也容忍（与 screenshot_commit 同口径）
    let data_url = if b64.starts_with("data:") {
        b64.to_string()
    } else {
        format!("data:image/png;base64,{b64}")
    };
    let w = sanitize_dim(width);
    let h = sanitize_dim(height);
    let id = state.pin.next_id();
    let label = format!("pin-{id}");
    let (px, py, lw, lh) = compute_pin_geometry(&app, x, y, w, h);

    // 先登记（超出上限时淘汰最旧并关窗）；建窗失败再回滚本次登记
    let evicted = state.pin.register(
        label.clone(),
        PinPayload {
            data_url,
            width: w,
            height: h,
        },
    );
    for old in &evicted {
        if old != &label {
            if let Some(win) = app.get_webview_window(old) {
                let _ = win.close();
            }
            tracing::info!(pin = %old, "贴图数超过上限，关闭最旧贴图");
        }
    }

    // v1.3.2 撤掉了 v1.3.0 修复④的独立 WebView2 数据目录（`pin-webview`）：同一进程
    // 只允许一个浏览器进程实例，换目录建环境会失败/挂起。贴图窗与主窗 / 浮窗 / 遮罩窗
    // 共享同一数据目录；真死锁主因见本函数 doc 注释（同步命令主线程建窗）。
    let builder = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App("index.html".into()))
        .title("ScreenTime Pin")
        .inner_size(lw, lh)
        .position(px, py)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .transparent(true)
        .focused(false);
    match builder.build() {
        Ok(_) => {
            // 先落状态再发事件；前端首次加载慢收不到事件也会主动 take_pin_ready
            let _ = app.emit_to(
                &label,
                "pin-ready",
                serde_json::json!({ "pin_id": label.clone() }),
            );
            tracing::info!(pin = %label, x = px, y = py, w = lw, h = lh, "贴图窗已创建");
            Ok(label)
        }
        Err(err) => {
            state.pin.remove(&label);
            Err(format!("创建贴图窗失败: {err}"))
        }
    }
}

/// 一次性取走指定贴图的载荷（前端 onMounted 主动拉取，消除 `pin-ready` 事件竞态）。
#[tauri::command]
pub fn take_pin_ready(
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
    pin_id: String,
) -> Option<PinPayload> {
    if !pin_id.starts_with("pin-") {
        return None;
    }
    state.pin.take_payload(&pin_id)
}

/// 关闭一张贴图（仅接受 `pin-` 前缀 label，避免误关主窗 / 悬浮条 / 遮罩窗）。
#[tauri::command]
pub fn close_pin_window(
    app: AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
    pin_id: String,
) -> bool {
    if !pin_id.starts_with("pin-") {
        return false;
    }
    let removed = state.pin.remove(&pin_id);
    let closed = match app.get_webview_window(&pin_id) {
        Some(win) => win.close().is_ok(),
        None => false,
    };
    removed || closed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(tag: &str) -> PinPayload {
        PinPayload {
            data_url: format!("data:image/png;base64,{tag}"),
            width: 200.0,
            height: 120.0,
        }
    }

    #[test]
    fn ids_start_at_one_and_increase() {
        let state = PinState::new();
        assert_eq!(state.next_id(), 1);
        assert_eq!(state.next_id(), 2);
        assert_eq!(state.next_id(), 3);
    }

    #[test]
    fn payload_is_one_shot() {
        let state = PinState::new();
        let label = "pin-1".to_string();
        assert!(state.register(label.clone(), payload("a")).is_empty());
        let got = state.take_payload(&label).expect("首次取载荷应成功");
        assert_eq!(got.data_url, "data:image/png;base64,a");
        assert_eq!((got.width, got.height), (200.0, 120.0));
        assert!(state.take_payload(&label).is_none(), "载荷只允许取走一次");
    }

    #[test]
    fn register_beyond_cap_evicts_oldest() {
        let state = PinState::new();
        for i in 1..=MAX_PINS {
            let evicted = state.register(format!("pin-{i}"), payload(&format!("p{i}")));
            assert!(evicted.is_empty(), "未超上限不应淘汰：{evicted:?}");
        }
        // 第 9 张：淘汰最旧的 pin-1，并返回给调用方关窗
        let evicted = state.register(format!("pin-{}", MAX_PINS + 1), payload("p9"));
        assert_eq!(evicted, vec!["pin-1".to_string()]);
        assert!(state.take_payload("pin-1").is_none(), "被淘汰贴图的载荷必须释放");
        assert!(state.take_payload("pin-2").is_some(), "其余贴图不受影响");
        // 再登记第 10 张：淘汰 pin-2
        let evicted = state.register(format!("pin-{}", MAX_PINS + 2), payload("p10"));
        assert_eq!(evicted, vec!["pin-2".to_string()]);
    }

    #[test]
    fn remove_frees_order_slot_without_extra_eviction() {
        let state = PinState::new();
        for i in 1..=MAX_PINS {
            state.register(format!("pin-{i}"), payload(&format!("p{i}")));
        }
        // 关掉 pin-3 后再新建：总数仍为 8，不应淘汰任何贴图
        assert!(state.remove("pin-3"));
        assert!(state.take_payload("pin-3").is_none());
        let evicted = state.register("pin-new".to_string(), payload("pnew"));
        assert!(evicted.is_empty(), "先释放名额则不应再淘汰：{evicted:?}");
        // 重复 remove 返回 false，不影响其他贴图
        assert!(!state.remove("pin-3"));
        assert!(state.take_payload("pin-1").is_some());
    }

    #[test]
    fn target_rect_scales_by_monitor_scale_and_adds_origin() {
        // 副屏在主屏右侧：物理原点 (1920, 0)，125% 缩放；选区逻辑 (100.4, 50.6) 200×100
        let r = target_rect((1920, 0), 1.25, 100.4, 50.6, 200.0, 100.0);
        assert_eq!((r.x, r.y, r.w, r.h), (2046, 63, 250, 125));
        // 非法 scale 按 1.0；零/负尺寸夹紧到 1px；NaN 坐标不产生黑洞
        let r = target_rect((0, 0), 0.0, f64::NAN, 10.0, 0.0, -5.0);
        assert_eq!((r.x, r.y, r.w, r.h), (0, 10, 1, 1));
    }

    #[test]
    fn resolve_pin_position_falls_back_to_primary_top_right_when_offscreen() {
        let mon = [Rect::new(0, 0, 1920, 1080)];
        let primary = Rect::new(0, 0, 1920, 1080);
        // 在屏内：保持原位（贴边也不该被挪走）
        let inside = Rect::new(100, 100, 200, 120);
        assert_eq!(resolve_pin_position(inside, &mon, primary), (100, 100));
        // 远在所有屏幕之外（如副屏拔掉后的遗留坐标）：回落到主屏右上角并留 24px 边距
        let outside = Rect::new(-500, -400, 200, 120);
        assert_eq!(
            resolve_pin_position(outside, &mon, primary),
            (1920 - 200 - FALLBACK_MARGIN, FALLBACK_MARGIN)
        );
        // 某块副屏可见（含负坐标）：保持原位
        let dual = [Rect::new(0, 0, 1920, 1080), Rect::new(-2560, 0, 2560, 1440)];
        let on_left = Rect::new(-300, 100, 200, 120);
        assert_eq!(resolve_pin_position(on_left, &dual, primary), (-300, 100));
    }

    #[test]
    fn sanitize_dim_clamps_bad_values() {
        assert_eq!(sanitize_dim(200.0), 200.0);
        assert_eq!(sanitize_dim(0.0), 1.0);
        assert_eq!(sanitize_dim(-10.0), 1.0);
        assert_eq!(sanitize_dim(f64::NAN), 1.0);
        assert_eq!(sanitize_dim(1e9), MAX_DIM);
    }
}
