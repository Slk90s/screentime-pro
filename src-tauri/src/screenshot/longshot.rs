//!
//! screenshot/longshot.rs — 滚动截长图（v1.3.4 重启版）。
//!
//! ## v1.1.1 旧「滑动截长图」为什么被移除，本版怎么绕开（模块头是重启的合同）
//!
//! 旧版三条死因（见 `mod.rs` 修改历史与 docs/SHOTFIX-ARCHITECTURE-2026-10-17.md）：
//!   ① 交互自相矛盾：长截图做在遮罩窗里，而遮罩窗是 `always_on_top` 全屏窗，
//!      本身吃掉所有滚轮事件 → 用户根本无法滚动页面（这不是算法缺陷，换匹配
//!      算法也救不了）；
//!   ② macOS 100% 不可用：首帧走 SCK（当时恒 1920×1080）+ 后续帧走 xcap
//!      （真实物理分辨率），两套帧源尺寸对不上，尺寸守卫必炸；
//!   ③ 自动滚动依赖 enigo：MSRV 1.77→1.85 + macOS 新权限 + Wayland 不支持。
//!
//! 本版对策（三条一一对应）：
//!   ① **手动滚动 + 后台采样**：进入长截图后遮罩窗整体 `set_ignore_cursor_events(true)`
//!      （滚轮直达页面，死结解除），控制 UI 移到独立小浮窗 `longshot-ctl`（同
//!      `pin-*` 建窗模式——⚠️ 必须在 async 命令里建窗，见 pin.rs v1.3.3 教训）；
//!   ② **帧源三平台统一 xcap**：所有帧都由 `capture_with_xcap` 同源函数抓取
//!      （物理分辨率 + 归一几何），不再混 SCK/xcap 两套帧源；macOS 的屏幕录制
//!      权限已由普通截图闸门（`macos::ensure_ready`）保证；
//!   ③ **零新依赖**：不做自动滚动，用户正常滚轮滚页面，后台线程周期抓帧 +
//!      行哈希对齐拼接（滚动是用户手动的，enigo 不再需要）。
//!
//! ## 防卡死设计（本项目卡死史的血泪合同）
//!   - 采样/拼接/编码全在独立 std::thread：不碰 db 锁、不碰主线程、不建窗
//!     （除 begin 命令本身在 async runtime 建控制浮窗）；主线程零参与 →
//!     即使抓帧出错，用户随时可取消；
//!   - 结束时 PNG 先写**临时文件**再由前端 `longshot_take_result` 拉取 base64
//!     （2 万像素高的 PNG base64 ~70MB，直接走事件 payload 有 JSON 卡顿风险）；
//!   - 三重限制闸任一触顶自动收尾并保留已拼内容：总高 ≤ 20000px（GPU 纹理
//!     上限，浏览器自家全页截图同量级）/ 200 帧 / 60 秒。
//!
//! ## 拼接算法（1D 行哈希，O(重叠) 期望）
//!   - 每帧裁出选区后按行算 FNV-1a 哈希；新帧的**头部**与缓冲**尾部**找最长
//!     重叠（滚动向下时新内容在下方，帧顶与已拼缓冲尾重叠）；
//!   - 重叠 == 帧高 → 内容无变化 → 跳帧并降频（自适应：连续 8 次无变化
//!     150ms→400ms，一有变化立即恢复）；
//!   - 重叠 ≥ 60% 帧高 → 正常拼接（只追加新行）；
//!   - 否则（翻页/懒加载跳变）→ 插入 2px 分隔线 + 整帧追加，标「断点」，
//!     不让单次跳变毁掉整段。

use crate::screenshot::{encode_png, CAPTURE_WINDOW_LABEL};
use base64::Engine as _;
use image::RgbaImage;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// 总高上限（物理像素）。GPU 纹理与浏览器全页截图同量级，再高没有渲染意义。
pub const MAX_HEIGHT: u32 = 20000;
/// 单次会话帧数上限（防无限采样内存膨胀）。
pub const MAX_FRAMES: u32 = 200;
/// 单次会话时长上限（防用户忘了点完成长期占用 CPU）。
pub const MAX_DURATION: Duration = Duration::from_secs(60);
/// 基础采样间隔（滚动跟手）。
pub const BASE_INTERVAL_MS: u64 = 150;
/// 空闲降频间隔（内容连续无变化时）。
pub const IDLE_INTERVAL_MS: u64 = 400;
/// 连续跳帧多少次后降频（8 × 150ms ≈ 1.2s）。
const IDLE_STREAK_TO_SLOW: u32 = 8;
/// 正常拼接要求的最小重叠比例（%）。低于视为内容跳变，走断点分隔线。
const OVERLAP_MIN_RATIO: u64 = 60;
/// 断点分隔线厚度（物理像素）。
const SEPARATOR_HEIGHT: u32 = 2;
/// 控制浮窗 label。
pub const CTL_LABEL: &str = "longshot-ctl";

/// 采样基准：选区所在显示器的归一物理几何（`capture_with_xcap` 同源口径）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonGeom {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// 长截图选区（相对冻结帧的物理像素矩形）。
#[derive(Clone, Copy, Debug)]
pub struct SelRect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

/// 结束原因（随 `longshot-done` 事件发给前端，控制浮窗与主窗横幅据此提示）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    /// 用户点了「完成」。
    Manual,
    /// 触达 20000px 总高上限。
    HeightLimit,
    /// 触达 200 帧上限。
    FramesLimit,
    /// 触达 60 秒时长上限。
    Timeout,
}

impl FinishReason {
    fn as_str(self) -> &'static str {
        match self {
            FinishReason::Manual => "manual",
            FinishReason::HeightLimit => "height_limit",
            FinishReason::FramesLimit => "frames_limit",
            FinishReason::Timeout => "timeout",
        }
    }
}

/// 拼接缓冲（行式存储：避免每帧 realloc 整图；最终一次性 from_raw 成图）。
struct SampleBuf {
    width: u32,
    /// RGBA 行数据（`rows.len() == width * 4 * height`）。
    rows: Vec<u8>,
    hashes: Vec<u64>,
    frames: u32,
}

impl SampleBuf {
    fn new(width: u32) -> Self {
        Self {
            width,
            rows: Vec::new(),
            hashes: Vec::new(),
            frames: 0,
        }
    }

    fn height(&self) -> u32 {
        if self.width == 0 {
            0
        } else {
            self.rows.len() as u32 / (self.width * 4)
        }
    }

    fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 追加一整段行数据（含哈希）。调用方保证 `pixels.len() == width * 4 * n_rows`。
    fn append_rows(&mut self, pixels: &[u8], hashes: &[u64]) {
        debug_assert_eq!(pixels.len(), hashes.len() * (self.width as usize) * 4);
        self.rows.extend_from_slice(pixels);
        self.hashes.extend_from_slice(hashes);
    }

    /// 插入断点分隔线（整宽 2px，中性灰），并计入哈希（分隔线自身是唯一行）。
    fn append_separator(&mut self) {
        let stride = (self.width * 4) as usize;
        for _ in 0..SEPARATOR_HEIGHT {
            let mut row = vec![0u8; stride];
            for px in row.chunks_exact_mut(4) {
                px.copy_from_slice(&[128, 128, 128, 255]);
            }
            let h = fnv_row(&row);
            self.rows.extend_from_slice(&row);
            self.hashes.push(h);
        }
    }

    /// 成图（缓冲为空返回 None）。
    fn into_image(self) -> Option<RgbaImage> {
        if self.rows.is_empty() || self.width == 0 {
            return None;
        }
        RgbaImage::from_raw(self.width, self.height(), self.rows)
    }
}

/// 单行 FNV-1a 哈希（64 位）。像素行比对用哈希而非逐字节，拼接对齐才可行。
fn fnv_row(row: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in row {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// 整帧行哈希表。
fn row_hashes(img: &RgbaImage) -> Vec<u64> {
    let stride = (img.width() * 4) as usize;
    let raw = img.as_raw();
    (0..img.height())
        .map(|y| fnv_row(&raw[y as usize * stride..(y as usize + 1) * stride]))
        .collect()
}

/// 找新帧头部与缓冲尾部的最长重叠 k（`buf[B-k..] == cur[0..k]`）。
///
/// 实现：首行哈希定位候选 + 逐段验证；快路径整帧相同（k == cur.len()）单独判。
/// 期望 O(重叠长度)，最坏 O(n²)（大面积重复行，如纯色页面——此时验证也很快短路）。
fn longest_head_overlap(buf: &[u64], cur: &[u64]) -> usize {
    if cur.is_empty() || buf.is_empty() {
        return 0;
    }
    let max_k = buf.len().min(cur.len());
    // 快路径：整帧重复（页面没滚）
    if buf.len() >= cur.len() && buf[buf.len() - cur.len()..] == cur[..] {
        return cur.len();
    }
    // 首行哈希候选（在缓冲尾部窗口内，从大到小尝试）
    let window_start = buf.len().saturating_sub(max_k);
    let first = cur[0];
    let mut candidates: Vec<usize> = buf[window_start..]
        .iter()
        .enumerate()
        .filter(|(_, h)| **h == first)
        .map(|(i, _)| window_start + i)
        .collect();
    candidates.sort_unstable_by(|a, b| b.cmp(a)); // 大偏移在前 = 长重叠优先
    for &p in &candidates {
        let k = buf.len() - p;
        if buf[p..] == cur[..k] {
            return k;
        }
    }
    0
}

/// 会话共享数据（采样线程持有写，命令侧只读统计）。
/// 字段 `pub(crate)`：`mod.rs` 的 `begin_capture_with_session` 在新截图开始前
/// 需要直接置 stop/discard（自动退出长截图）。
pub(crate) struct ActiveLongshot {
    pub(crate) seq: u64,
    pub(crate) mon: MonGeom,
    pub(crate) sel: SelRect,
    pub(crate) shared: Arc<Mutex<SampleBuf>>,
    pub(crate) stop: Arc<AtomicBool>,
    /// exit（放弃拼接回到编辑）与 finish（出图）的分流标记。
    pub(crate) discard: Arc<AtomicBool>,
}

/// 长截图运行态（`AppState.longshot`；None = 未激活）。
#[derive(Default)]
pub struct LongshotState(pub Mutex<Option<ActiveLongshot>>);

impl LongshotState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_active(&self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    pub fn active_seq(&self) -> Option<u64> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|s| s.seq)
    }
}

/// 采样线程主体：抓帧 → 裁选区 → 行哈希对齐 → 拼接 → 进度事件。
/// 退出路径只有一条（本函数尾部统一收尾），结束原因由 `finish_reason` 决定。
fn sampling_loop(
    app: AppHandle,
    seq: u64,
    mon: MonGeom,
    sel: SelRect,
    shared: Arc<Mutex<SampleBuf>>,
    stop: Arc<AtomicBool>,
    discard: Arc<AtomicBool>,
) {
    let started = Instant::now();
    let mut interval = BASE_INTERVAL_MS;
    let mut idle_streak: u32 = 0;
    let mut reason: Option<FinishReason> = None;

    while !stop.load(Ordering::Acquire) {
        std::thread::sleep(Duration::from_millis(interval));
        if stop.load(Ordering::Acquire) {
            break;
        }
        if started.elapsed() >= MAX_DURATION {
            reason = Some(FinishReason::Timeout);
            break;
        }

        // 抓帧：固定在选区所在显示器（几何匹配），保证帧源稳定。
        let frame = match capture_monitor(mon) {
            Ok(img) => img,
            Err(err) => {
                tracing::warn!(error = %err, "长截图抓帧失败，跳过本帧");
                continue;
            }
        };
        // 裁选区（帧几何与选区同坐标系；越界时 clamp 由 capture 侧保证尺寸一致）
        let crop_w = sel.w.min(frame.width().saturating_sub(sel.x.max(0) as u32));
        let crop_h = sel.h.min(frame.height().saturating_sub(sel.y.max(0) as u32));
        if crop_w == 0 || crop_h == 0 {
            continue;
        }
        let crop = image::imageops::crop_imm(
            &frame,
            sel.x.max(0) as u32,
            sel.y.max(0) as u32,
            crop_w,
            crop_h,
        )
        .to_image();
        let hashes = row_hashes(&crop);

        let mut buf = shared.lock().unwrap_or_else(|e| e.into_inner());
        // 尺寸守卫：首帧定宽，后续帧宽度不一致（异常分辨率切换）直接丢弃
        if !buf.is_empty() && buf.width != crop_w {
            drop(buf);
            continue;
        }
        if buf.is_empty() {
            buf.width = crop_w;
        }

        let overlap = longest_head_overlap(&buf.hashes, &hashes);
        if overlap == hashes.len() {
            // 内容无变化（页面没滚）：跳帧 + 空闲降频
            idle_streak += 1;
            if idle_streak >= IDLE_STREAK_TO_SLOW {
                interval = IDLE_INTERVAL_MS;
            }
            continue;
        }
        idle_streak = 0;
        interval = BASE_INTERVAL_MS;

        let new_rows = (hashes.len() - overlap) as u32;
        let cur_h = buf.height();
        // 限制闸：高度优先，其次帧数（都保留已拼内容，不崩溃）
        if cur_h + new_rows > MAX_HEIGHT {
            reason = Some(FinishReason::HeightLimit);
            break;
        }
        if buf.frames + 1 > MAX_FRAMES {
            reason = Some(FinishReason::FramesLimit);
            break;
        }

        // 断点判定：非首帧且重叠不足 → 内容跳变（翻页/懒加载），插分隔线
        if !buf.is_empty() && (overlap as u64) * 100 < (hashes.len() as u64) * OVERLAP_MIN_RATIO {
            buf.append_separator();
            // 分隔线自身高度也要计入总高闸
            if buf.height() + hashes.len() as u32 > MAX_HEIGHT {
                reason = Some(FinishReason::HeightLimit);
                break;
            }
        }
        let from = overlap;
        let stride = (crop_w * 4) as usize;
        let pixels = &crop.as_raw()[from * stride..];
        buf.append_rows(pixels, &hashes[from..]);
        buf.frames += 1;
        let h = buf.height();
        let frames = buf.frames;
        drop(buf);
        let _ = app.emit_to(
            CTL_LABEL,
            "longshot-progress",
            serde_json::json!({ "seq": seq, "frames": frames, "height": h }),
        );
        let _ = app.emit_to(
            CAPTURE_WINDOW_LABEL,
            "longshot-progress",
            serde_json::json!({ "seq": seq, "frames": frames, "height": h }),
        );
    }

    // ===== 统一收尾（无论谁触发 stop）=====
    let discard = discard.load(Ordering::Acquire);
    let reason = reason.unwrap_or(FinishReason::Manual);
    // 清运行态（seq 匹配才清：新一轮 begin 不会与旧线程并发——begin 前置校验挡住）
    {
        let state = app.try_state::<crate::AppState>();
        if let Some(st) = state {
            let mut guard = st.longshot.0.lock().unwrap_or_else(|e| e.into_inner());
            if guard.as_ref().map(|s| s.seq) == Some(seq) {
                *guard = None;
            }
        }
    }
    // 解除遮罩窗穿透（exit 回编辑 / done 出图，都要恢复鼠标事件）
    if let Some(cap) = app.get_webview_window(CAPTURE_WINDOW_LABEL) {
        let _ = cap.set_ignore_cursor_events(false);
    }
    // 关控制浮窗
    if let Some(ctl) = app.get_webview_window(CTL_LABEL) {
        let _ = ctl.close();
    }
    if discard {
        let _ = app.emit_to(
            CAPTURE_WINDOW_LABEL,
            "longshot-exited",
            serde_json::json!({ "seq": seq }),
        );
        tracing::info!(seq, "长截图已取消，回到截图编辑");
        return;
    }

    // 出图：写临时文件（大 PNG 不走事件 payload），前端 take_result 拉取
    let (w, h, frames, png) = {
        let mut buf = shared.lock().unwrap_or_else(|e| e.into_inner());
        let taken = std::mem::replace(&mut *buf, SampleBuf::new(0));
        let (w, h, frames) = (taken.width, taken.height(), taken.frames);
        let png = taken.into_image().map(|img| encode_png(&img).ok()).unwrap_or(None);
        (w, h, frames, png)
    };
    match png {
        Some(bytes) => {
            let path = match pending_result_path(&app) {
                Ok(p) => p,
                Err(e) => {
                    tracing::error!(error = %e, "长截图结果临时目录不可用");
                    return;
                }
            };
            if let Err(e) = std::fs::write(&path, &bytes) {
                tracing::error!(error = %e, path = %path.display(), "长截图结果写盘失败");
                return;
            }
            let _ = app.emit_to(
                CAPTURE_WINDOW_LABEL,
                "longshot-done",
                serde_json::json!({
                    "seq": seq,
                    "reason": reason.as_str(),
                    "width": w,
                    "height": h,
                    "frames": frames,
                    "bytes": bytes.len(),
                }),
            );
            tracing::info!(seq, w, h, frames, reason = reason.as_str(), "长截图完成");
        }
        None => {
            // 缓冲为空（从未捕获到新内容）：按退出处理
            let _ = app.emit_to(
                CAPTURE_WINDOW_LABEL,
                "longshot-exited",
                serde_json::json!({ "seq": seq }),
            );
            tracing::info!(seq, "长截图无有效内容，退出");
        }
    }
}

/// 临时结果文件路径（app_local_data/longshot-pending.png）。
fn pending_result_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("应用数据目录不可用: {e}"))?;
    Ok(dir.join("longshot-pending.png"))
}

/// 在指定显示器上抓帧（几何匹配 `mon`），帧源与 `capture_with_xcap` 同一 xcap 管线。
/// 找不到匹配屏（拓扑变化/休眠唤醒）时回落光标屏，保证会话可继续。
fn capture_monitor(mon: MonGeom) -> Result<RgbaImage, String> {
    let monitors = xcap::Monitor::all().map_err(|e| format!("枚举显示器失败: {e}"))?;
    let target = monitors
        .iter()
        .find(|m| {
            let scale = m.scale_factor().unwrap_or(1.0) as f64;
            let (mx_raw, my_raw) = (m.x().unwrap_or(0), m.y().unwrap_or(0));
            // 与 capture_with_xcap 相同的归一口径：Windows 物理直读，其余 × scale
            #[cfg(target_os = "windows")]
            let (mx, my) = (mx_raw, my_raw);
            #[cfg(not(target_os = "windows"))]
            let (mx, my) = (
                (f64::from(mx_raw) * scale).round() as i32,
                (f64::from(my_raw) * scale).round() as i32,
            );
            let (mw, mh) = (m.width().unwrap_or(0) as i32, m.height().unwrap_or(0) as i32);
            mx == mon.x && my == mon.y && mw == mon.w && mh == mon.h
        })
        .cloned()
        .or_else(|| {
            monitors
                .iter()
                .find(|m| m.is_primary().unwrap_or(false))
                .cloned()
                .or_else(|| monitors.first().cloned())
        })
        .ok_or_else(|| "未找到可用显示器".to_string())?;
    let img = target
        .capture_image()
        .map_err(|e| format!("屏幕捕获失败: {e}"))?;
    Ok(img)
}

// ===== IPC 命令（v1.3.4，+4）=====

/// 进入长截图模式：校验会话与选区 → 抓基准帧定显示器 → 遮罩窗穿透 →
/// 建控制浮窗 → 启动采样线程。
///
/// ⚠️ **必须保持 async**：控制浮窗在本命令里建（v1.3.3 教训——同步命令跑在
/// 主线程，同步 `build()` 等 WebView2 回调会自死锁，Windows 真机复现过）。
#[tauri::command]
pub async fn longshot_begin(
    app: AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
    capture_seq: u64,
    // 选区物理坐标（前端按 `payload.scale_factor` 换算，相对冻结帧）。
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> Result<(), String> {
    if state.longshot.is_active() {
        return Err("长截图已在进行中".into());
    }
    let shot = app
        .try_state::<crate::screenshot::ScreenshotState>()
        .ok_or_else(|| "截图状态未初始化".to_string())?;
    // 会话校验：序号必须命中当前冻结帧（过期请求直接拒绝）
    {
        let guard = shot.frame.lock().unwrap_or_else(|e| e.into_inner());
        let frame = guard
            .as_ref()
            .ok_or_else(|| "截图会话已结束".to_string())?;
        if frame.seq != capture_seq {
            return Err("截图会话已过期".into());
        }
    }

    // 选区消毒：物理像素、正尺寸、上限
    let sx = if x.is_finite() { x.round() as i32 } else { 0 };
    let sy = if y.is_finite() { y.round() as i32 } else { 0 };
    let sw = if w.is_finite() { w.round().max(1.0) as u32 } else { 1 };
    let sh = if h.is_finite() { h.round().max(1.0) as u32 } else { 1 };
    let sel = SelRect { x: sx, y: sy, w: sw, h: sh };

    // 基准帧：定显示器几何（与冻结帧同屏——光标此刻就在该屏上）。
    // 帧源统一 xcap：三平台同一管线，物理分辨率一致（旧版 SCK/xcap 混帧问题不复存在）。
    let (_, mx, my, mw, mh, _) =
        crate::screenshot::capture_with_xcap().map_err(|e| format!("长截图抓基准帧失败: {e}"))?;
    let mon = MonGeom { x: mx, y: my, w: mw, h: mh };
    // 选区必须落在基准帧内（框选屏与当前光标屏不一致的罕见场景，直接报错）
    if sx < 0 || sy < 0 || sx + sw as i32 > mw || sy + sh as i32 > mh {
        return Err("选区超出屏幕范围，无法进行长截图".into());
    }

    // 遮罩窗穿透：滚轮直达页面（v1.1.1 死结的解除点）
    let capture = app
        .get_webview_window(CAPTURE_WINDOW_LABEL)
        .ok_or_else(|| "遮罩窗不可用".to_string())?;
    capture
        .set_ignore_cursor_events(true)
        .map_err(|e| format!("遮罩窗穿透失败: {e}"))?;
    let _ = app.emit_to(
        CAPTURE_WINDOW_LABEL,
        "longshot-mode",
        serde_json::json!({ "seq": capture_seq, "active": true }),
    );

    // 控制浮窗（async 命令里建窗——v1.3.3 教训）；失败回滚穿透
    let ctl = build_ctl_window(&app);
    if let Err(err) = ctl {
        let _ = capture.set_ignore_cursor_events(false);
        let _ = app.emit_to(
            CAPTURE_WINDOW_LABEL,
            "longshot-mode",
            serde_json::json!({ "seq": capture_seq, "active": false }),
        );
        return Err(format!("创建长截图控制窗失败: {err}"));
    }

    let stop = Arc::new(AtomicBool::new(false));
    let discard = Arc::new(AtomicBool::new(false));
    let shared = Arc::new(Mutex::new(SampleBuf::new(sw)));
    {
        let mut guard = state.longshot.0.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(ActiveLongshot {
            seq: capture_seq,
            mon,
            sel,
            shared: shared.clone(),
            stop: stop.clone(),
            discard: discard.clone(),
        });
    }
    let thread_app = app.clone();
    let _ = std::thread::Builder::new()
        .name("longshot-sampler".into())
        .spawn(move || {
            sampling_loop(thread_app, capture_seq, mon, sel, shared, stop, discard);
        });
    tracing::info!(
        seq = capture_seq,
        sx,
        sy,
        sw,
        sh,
        mon_x = mon.x,
        mon_y = mon.y,
        "长截图开始"
    );
    Ok(())
}

/// 控制浮窗几何：主屏右下角（360×64 逻辑尺寸，`FALLBACK_MARGIN` 同 pin 24px 习惯）。
fn build_ctl_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    let builder = WebviewWindowBuilder::new(app, CTL_LABEL, WebviewUrl::App("index.html".into()))
        .title("ScreenTime Longshot")
        .inner_size(360.0, 64.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(true);
    // 右下角定位：拿主窗显示器几何（拿不到就默认位置，前端 CSS 兜底）
    if let Some(main) = app.get_webview_window("main") {
        if let Ok(Some(m)) = main.current_monitor() {
            let scale = m.scale_factor();
            let (mw, mh) = (m.size().width as f64, m.size().height as f64);
            let lw = 360.0 / scale;
            let lh = 64.0 / scale;
            let x = (mw / scale) - lw - 24.0 / scale;
            let y = (mh / scale) - lh - 24.0 / scale;
            return builder.position(x.max(0.0), y.max(0.0)).build().map_err(|e| e.to_string());
        }
    }
    builder.build().map_err(|e| e.to_string())
}

/// 结束长截图（控制浮窗「完成」按钮）：置 stop，采样线程统一收尾出图。
#[tauri::command]
pub async fn longshot_finish(
    app: AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
) -> Result<(), String> {
    let session = state
        .longshot
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|s| (s.stop.clone(), s.seq))
        .ok_or_else(|| "长截图未在进行中".to_string())?;
    session.0.store(true, Ordering::Release);
    tracing::info!(seq = session.1, action = "longshot_finish_requested");
    Ok(())
}

/// 取消长截图（放弃拼接，回到截图编辑状态）：置 stop + discard，线程恢复穿透。
#[tauri::command]
pub async fn longshot_exit(
    app: AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
) -> Result<(), String> {
    let session = state
        .longshot
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|s| (s.stop.clone(), s.discard.clone(), s.seq))
        .ok_or_else(|| "长截图未在进行中".to_string())?;
    session.0.store(true, Ordering::Release);
    session.1.store(true, Ordering::Release);
    tracing::info!(seq = session.2, action = "longshot_exit_requested");
    Ok(())
}

/// 前端拉取长截图结果（base64 PNG）：收到 `longshot-done` 后调用，
/// 再走 `screenshot_commit` 既有管线（剪贴板 / 归档 / 遮罩收尾）。
#[tauri::command]
pub fn longshot_take_result(
    app: AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::AppState>>,
) -> Result<String, String> {
    let _ = &state; // 预留：未来按 seq 校验结果归属
    let path = pending_result_path(&app)?;
    let bytes = std::fs::read(&path).map_err(|e| format!("读取长截图结果失败: {e}"))?;
    // 取走即删（一次性载荷，避免残留占盘）
    let _ = std::fs::remove_file(&path);
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

// ===== 单元测试 =====

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// 1×W 纯色行的辅助图（行哈希可比对）。
    fn img_with_row_hashes(width: u32, hashes: &[u64]) -> RgbaImage {
        let mut img = RgbaImage::new(width, hashes.len() as u32);
        for (y, h) in hashes.iter().enumerate() {
            // 把哈希低 32 位塞进前两个像素，保证不同 hash → 不同行内容
            let bytes = h.to_le_bytes();
            for i in 0..2u32 {
                let px = img.get_pixel_mut(i.min(width - 1), y as u32);
                px.0[0] = bytes[i as usize * 2];
                px.0[1] = bytes[i as usize * 2 + 1];
            }
        }
        img
    }

    #[test]
    fn row_hash_stable_and_distinct() {
        let a = vec![1u8, 2, 3, 255, 4, 5, 6, 255];
        let b = vec![1u8, 2, 3, 255, 4, 5, 6, 254];
        assert_eq!(fnv_row(&a), fnv_row(&a));
        assert_ne!(fnv_row(&a), fnv_row(&b));
    }

    #[test]
    fn overlap_full_when_identical() {
        let cur = vec![1, 2, 3, 4];
        let mut buf = vec![9u64; 4];
        buf.extend_from_slice(&cur);
        assert_eq!(longest_head_overlap(&buf, &cur), 4);
    }

    #[test]
    fn overlap_scrolled_by_two() {
        // 页面向下滚 2 行：帧内容 = buf 尾 3 行 + 2 行新内容
        let cur = vec![8, 9, 4, 5];
        let buf = vec![1u64, 2, 3, 8, 9];
        // buf 尾部与 cur 头部最长重叠 = [8,9] = 2
        assert_eq!(longest_head_overlap(&buf, &cur), 2);
    }

    #[test]
    fn overlap_none_on_jump() {
        let cur = vec![100, 101];
        let buf = vec![1u64, 2, 3];
        assert_eq!(longest_head_overlap(&buf, &cur), 0);
    }

    #[test]
    fn sample_buf_append_and_separator() {
        // width=2 → 每行 8 字节；2 行 = 16 字节
        let mut buf = SampleBuf::new(2);
        buf.append_rows(&[1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16], &[10, 20]);
        assert_eq!(buf.height(), 2);
        assert_eq!(buf.frames, 0);
        buf.append_separator();
        assert_eq!(buf.height(), 4);
        let img = buf.into_image().unwrap();
        assert_eq!(img.dimensions(), (2, 4));
        // 分隔线是灰色
        assert_eq!(img.get_pixel(0, 2), &Rgba([128, 128, 128, 255]));
    }

    #[test]
    fn sample_buf_empty_into_none() {
        assert!(SampleBuf::new(10).into_image().is_none());
    }

    #[test]
    fn real_frame_alignment() {
        // 两帧真实图（宽度 4）：帧1 = 5 行，帧2 = 帧1 下滚 2 行（尾 3 行 + 2 新行）。
        // img_with_row_hashes 只保证各行内容可区分；行哈希以 row_hashes 实算为准。
        let img1 = img_with_row_hashes(4, &(1u64..=5).collect::<Vec<u64>>());
        let hashes1 = row_hashes(&img1);

        let mut buf = SampleBuf::new(4);
        buf.append_rows(img1.as_raw(), &hashes1);
        buf.frames += 1;

        let img2 = img_with_row_hashes(4, &vec![3u64, 4, 5, 6, 7]);
        let hashes2 = row_hashes(&img2);
        let overlap = longest_head_overlap(&buf.hashes, &hashes2);
        assert_eq!(overlap, 3); // 尾 3 行重叠

        buf.append_rows(&img2.as_raw()[overlap * 16..], &hashes2[overlap..]);
        buf.frames += 1;
        assert_eq!(buf.height(), 7);
        let expect: Vec<u64> = hashes1.iter().chain(hashes2[3..].iter()).copied().collect();
        assert_eq!(buf.hashes, expect);
    }
}
