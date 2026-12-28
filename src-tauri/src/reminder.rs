//! 使用提醒通知（v1.3.0 · P7-M4 / P7-C，纯逻辑判定 + 配置/运行态读写 + 通知 IPC）
//!
//! ## 口径（P7 决策记录）
//! - MVP 只做三条规则：`daily_total_limit`（每日总时长上限）、`app_daily_limit`（单应用每日上限）、
//!   `continuous_limit`（连续使用休息）；不做静默时段 / 定时总结 / 阻断锁屏（Phase 2）。
//! - 同一规则同一周期只提醒一次；跨天（本地日期变化）自动清空已触发集合；
//!   运行态持久化到 `settings` 键 `reminder_state`，重启当天不重复轰炸。
//! - 配置存 `settings` 键 `reminder_config`（JSON，缺省关闭；**无 DDL**）。
//! - 通知文案国际化：Rust 判定 → `emit_to("main", "reminder-fired")` → 前端按 i18n 组文案 →
//!   调 `reminder_show_notification` 发系统通知；主窗口不可用时 Rust 用中文默认文案兜底并 warn。
//!
//! ## 判定节拍
//! 采样循环约 2s 一拍；DB 汇总由调用方每 30 拍（≈60s）刷新一次并放进 [`UsageSnapshot`]，
//! 其余拍复用缓存 + 内存 `active_seconds` 增量。本模块 [`step`] 是纯逻辑（时钟与增量外部传入），
//! 便于单测；时间字段 `date` 一律是**本地日历日期**（项目红线：`date('now')` 是 UTC，禁用）。
//!
//! 修改历史：
//!   - 2026-12-28 @v1.3.0: 修复 - 审查 G2/G3：系统通知改 `notify-rust` 直发（插件 `show()`
//!     把投递结果吞掉，失败降级失效）；连续使用规则改按规则独立计时与触发（原来全局单
//!     `continuous_fired` 使多条连续规则互相屏蔽、休息重置取最小值覆盖各自配置）。

use crate::db::AppDb;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// `settings` 表里的配置键名。
pub const SETTINGS_KEY: &str = "reminder_config";
/// `settings` 表里的运行态键名。
pub const STATE_KEY: &str = "reminder_state";
/// 合法规则类型。
pub const KINDS: [&str; 3] = ["daily_total_limit", "app_daily_limit", "continuous_limit"];
/// `continuous_limit` 未填 `break_reset_minutes` 时的默认休息重置分钟。
pub const DEFAULT_BREAK_RESET_MINUTES: u32 = 5;

/// 使用提醒总配置。缺省 = 关闭 + 空规则（升级零行为变化）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReminderConfig {
    pub enabled: bool,
    pub rules: Vec<ReminderRule>,
}

/// 单条提醒规则。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ReminderRule {
    /// 前端生成的唯一 id（后端仅透传与做触发 key）
    pub id: String,
    /// 规则类型：daily_total_limit | app_daily_limit | continuous_limit
    pub kind: String,
    pub enabled: bool,
    /// 阈值分钟数（>0）
    pub minutes: u32,
    /// 仅 `app_daily_limit`：目标应用进程名（如 chrome.exe）
    pub process_name: Option<String>,
    /// 仅 `continuous_limit`：空闲多久算一次休息重置，缺省 [`DEFAULT_BREAK_RESET_MINUTES`]
    pub break_reset_minutes: Option<u32>,
}

impl Default for ReminderRule {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: "daily_total_limit".to_string(),
            enabled: true,
            minutes: 30,
            process_name: None,
            break_reset_minutes: None,
        }
    }
}

impl ReminderConfig {
    /// 启动 / 读取：从 `settings` 取 JSON；缺键 → 默认关闭；解析失败 → warn 回退默认。
    pub fn load(db: &AppDb) -> Self {
        let Some(raw) = db.get_setting(SETTINGS_KEY) else {
            return Self::default();
        };
        match serde_json::from_str(&raw) {
            Ok(cfg) => cfg,
            Err(err) => {
                tracing::warn!(error = %err, "使用提醒配置解析失败，回退为关闭");
                Self::default()
            }
        }
    }

    /// 写入 `settings`（JSON 文本）。
    pub fn save(&self, db: &AppDb) -> Result<(), String> {
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        db.set_setting(SETTINGS_KEY, &json).map_err(|e| e.to_string())
    }
}

/// 取当前生效配置副本（命令层与采样循环共用）。
pub fn current_config(state: &crate::AppState) -> ReminderConfig {
    state
        .reminder_config
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// 保存前校验：规则类型合法、`minutes > 0`、单应用规则必须有 `process_name`、
/// 连续使用规则的休息重置分钟不能为 0。
pub fn validate(cfg: &ReminderConfig) -> Result<(), String> {
    for (index, rule) in cfg.rules.iter().enumerate() {
        let no = index + 1;
        if !KINDS.contains(&rule.kind.as_str()) {
            return Err(format!("第 {no} 条提醒规则：不支持的类型「{}」", rule.kind));
        }
        if rule.minutes == 0 {
            return Err(format!("第 {no} 条提醒规则：阈值分钟数必须大于 0"));
        }
        if rule.kind == "app_daily_limit"
            && rule
                .process_name
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
        {
            return Err(format!("第 {no} 条提醒规则：单应用上限必须指定应用"));
        }
        if rule.kind == "continuous_limit" && rule.break_reset_minutes == Some(0) {
            return Err(format!("第 {no} 条提醒规则：休息重置时间至少 1 分钟"));
        }
    }
    Ok(())
}

/// 采样循环喂给判定逻辑的用量快照。
#[derive(Clone, Debug, Default)]
pub struct UsageSnapshot {
    /// 本地日历日期 YYYY-MM-DD
    pub date: String,
    /// 今日全部应用已落库秒数（不含内存 active 未落库部分）
    pub total_seconds: i64,
    /// 今日各 process_name 已落库秒数
    pub per_app: HashMap<String, i64>,
    /// 当前前台进程；`None` = 没有活动会话（未追踪 / 暂停 / 无前台 / 空闲）
    pub active_process: Option<String>,
    /// 当前 active 会话的「今日有效」秒数（扣除尾部空闲并截断到今日零点；无会话为 0）
    pub active_seconds: i64,
}

/// 提醒运行态（日期、当日已触发集合、每条连续规则的独立计时）。
///
/// 持久化字段：`date` / `fired` / `continuous`；`idle_seconds` 与 `dirty` 只在内存中
/// （`#[serde(skip)]`），重启后空闲计时从 0 重新累计。
/// v1.3.0 修复（审查 G3）：连续使用计时由全局单值改为**按规则**的 `HashMap`——
/// 原来全局 `continuous_fired` 让阈值最低的那条连续规则触发后屏蔽其余全部连续规则。
/// 旧版 `reminder_state` 里的 `continuous_seconds` / `continuous_fired` 字段会被
/// serde 忽略（等价于连续计时清零一次，最多多提醒一次，可接受）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReminderRuntime {
    pub date: String,
    pub fired: HashSet<String>,
    /// 每条启用的连续使用规则的独立状态（key = 规则 id，空 id 用 `#index` 兜底）
    pub continuous: HashMap<String, ContinuousState>,
    #[serde(skip)]
    pub idle_seconds: u32,
    /// 是否需要落盘（仅触发 / 跨天 / 重置等变化时置 true，避免每拍写盘）
    #[serde(skip)]
    pub dirty: bool,
}

/// 单条连续使用规则的运行态（v1.3.0 审查 G3：随规则独立累计、独立触发与重置）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ContinuousState {
    /// 连续使用累计秒数（active 拍累加）
    pub seconds: u32,
    /// 本段连续工作内是否已触发（休息重置后回到 false）
    pub fired: bool,
}

impl ReminderRuntime {
    /// 从 `settings` 读运行态；缺键 / 解析失败 → 默认空态。
    pub fn load(db: &AppDb) -> Self {
        let Some(raw) = db.get_setting(STATE_KEY) else {
            return Self::default();
        };
        match serde_json::from_str(&raw) {
            Ok(rt) => rt,
            Err(err) => {
                tracing::warn!(error = %err, "提醒运行态解析失败，重置为空态");
                Self::default()
            }
        }
    }

    /// 若 `dirty` 则写一次 `settings`（序列化自动跳过内存字段）。
    pub fn persist_if_dirty(&mut self, db: &AppDb) {
        if !self.dirty {
            return;
        }
        match serde_json::to_string(self) {
            Ok(json) => match db.set_setting(STATE_KEY, &json) {
                Ok(()) => self.dirty = false,
                Err(err) => tracing::warn!(error = %err, "提醒运行态写盘失败，下拍重试"),
            },
            Err(err) => tracing::warn!(error = %err, "提醒运行态序列化失败"),
        }
    }

    /// 配置变更 / 停用：清空已触发集合与连续计时（避免关闭再启用立刻重触发）。
    pub fn reset_for_config_change(&mut self) {
        self.fired.clear();
        self.continuous.clear();
        self.idle_seconds = 0;
        self.dirty = true;
    }

    /// 跨天清理：清空当日已触发集合与连续计时。
    fn reset_for_new_day(&mut self, date: &str) {
        self.date = date.to_string();
        self.fired.clear();
        self.continuous.clear();
        self.idle_seconds = 0;
        self.dirty = true;
    }
}

/// 需要抛给前端的触发事件负载（`reminder-fired`）。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FiredReminder {
    pub rule_id: String,
    pub kind: String,
    pub minutes: u32,
    /// 仅 `app_daily_limit`：触发规则绑定的应用进程名（前端用于拼文案）
    pub app_name: Option<String>,
    /// 触发时的本地日期（前端/兜底文案用）
    pub date: String,
}

/// 单条连续使用规则的「休息重置」阈值（秒）；未配置缺省 5 分钟（至少 1 分钟）。
/// v1.3.0 修复（审查 G3）：改为按规则取值——原来取所有连续规则的最小值，
/// 会把其他规则各自配置的休息重置时间覆盖掉。
fn break_reset_seconds_of(rule: &ReminderRule) -> u32 {
    rule.break_reset_minutes
        .unwrap_or(DEFAULT_BREAK_RESET_MINUTES)
        .max(1)
        * 60
}

/// 连续规则的运行态 key（空 id 用 `#index` 兜底，与 `rule_key` 同思路）。
fn continuous_key(index: usize, rule: &ReminderRule) -> String {
    if rule.id.is_empty() {
        format!("#{index}")
    } else {
        rule.id.clone()
    }
}

/// 规则触发 key（同一天同一规则只提醒一次；偏移下标兜底空 id / 重复 id）。
fn rule_key(index: usize, rule: &ReminderRule, date: &str) -> String {
    let rid = if rule.id.is_empty() {
        format!("#{index}")
    } else {
        rule.id.clone()
    };
    format!("{index}:{rid}:{date}")
}

/// 每拍调用（约 2s 一次）。纯逻辑：返回本拍新触发的提醒（通常为空）。
///
/// - 跨天先清空已触发集合与连续计时；
/// - 配置关闭：不判定、不累计连续计时；
/// - 连续使用：存在 active → `continuous_seconds += dt` 且 `idle_seconds = 0`；
///   否则 `idle_seconds += dt`，达到休息重置阈值 → 连续计时归零且 `continuous_fired = false`；
/// - 触发条件：见各 `kind` 分支；第一条命中不提前返回，一拍内可同时触发多条规则。
pub fn step(
    cfg: &ReminderConfig,
    rt: &mut ReminderRuntime,
    snap: &UsageSnapshot,
    dt_seconds: i64,
) -> Vec<FiredReminder> {
    let dt = dt_seconds.max(0) as u32;
    if rt.date != snap.date {
        rt.reset_for_new_day(&snap.date);
    }
    let mut fired_out = Vec::new();
    if !cfg.enabled {
        return fired_out;
    }

    // ---- 连续使用计时（v1.3.0 审查 G3：按规则独立累计与重置）----
    let active = snap.active_process.is_some();
    if active {
        rt.idle_seconds = 0;
        for (index, rule) in cfg.rules.iter().enumerate() {
            if rule.enabled && rule.kind == "continuous_limit" {
                let st = rt.continuous.entry(continuous_key(index, rule)).or_default();
                st.seconds = st.seconds.saturating_add(dt);
            }
        }
    } else {
        rt.idle_seconds = rt.idle_seconds.saturating_add(dt);
        for (index, rule) in cfg.rules.iter().enumerate() {
            if !(rule.enabled && rule.kind == "continuous_limit") {
                continue;
            }
            // 仅在已有状态时检查重置（get_mut 而非 entry），避免无 active 拍往运行态塞空项
            if let Some(st) = rt.continuous.get_mut(&continuous_key(index, rule)) {
                // 各规则按自己的休息重置阈值归零（共享同一个全局空闲计数）
                if rt.idle_seconds >= break_reset_seconds_of(rule) && (st.seconds > 0 || st.fired) {
                    st.seconds = 0;
                    st.fired = false;
                    rt.dirty = true;
                }
            }
        }
    }
    // 清理已删除 / 已停用规则的残留状态，避免运行态随配置增删无限膨胀
    rt.continuous.retain(|key, _| {
        cfg.rules.iter().enumerate().any(|(index, rule)| {
            rule.enabled && rule.kind == "continuous_limit" && continuous_key(index, rule) == *key
        })
    });

    // ---- 逐条规则判定 ----
    for (index, rule) in cfg.rules.iter().enumerate() {
        if !rule.enabled {
            continue;
        }
        let threshold = (rule.minutes as i64) * 60;
        match rule.kind.as_str() {
            "daily_total_limit" => {
                let used = snap.total_seconds + snap.active_seconds;
                if used >= threshold {
                    let key = rule_key(index, rule, &snap.date);
                    if rt.fired.insert(key) {
                        rt.dirty = true;
                        fired_out.push(FiredReminder {
                            rule_id: rule.id.clone(),
                            kind: rule.kind.clone(),
                            minutes: rule.minutes,
                            app_name: None,
                            date: snap.date.clone(),
                        });
                    }
                }
            }
            "app_daily_limit" => {
                let Some(proc) = rule
                    .process_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                else {
                    continue;
                };
                let mut used = *snap.per_app.get(proc).unwrap_or(&0);
                if snap.active_process.as_deref() == Some(proc) {
                    used += snap.active_seconds;
                }
                if used >= threshold {
                    let key = rule_key(index, rule, &snap.date);
                    if rt.fired.insert(key) {
                        rt.dirty = true;
                        fired_out.push(FiredReminder {
                            rule_id: rule.id.clone(),
                            kind: rule.kind.clone(),
                            minutes: rule.minutes,
                            app_name: Some(proc.to_string()),
                            date: snap.date.clone(),
                        });
                    }
                }
            }
            "continuous_limit" => {
                // 无状态 = 从未累计（seconds=0 < threshold），无需 entry 创建
                if let Some(st) = rt.continuous.get_mut(&continuous_key(index, rule)) {
                    if (st.seconds as i64) >= threshold && !st.fired {
                        st.fired = true;
                        rt.dirty = true;
                        fired_out.push(FiredReminder {
                            rule_id: rule.id.clone(),
                            kind: rule.kind.clone(),
                            minutes: rule.minutes,
                            app_name: snap.active_process.clone(),
                            date: snap.date.clone(),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    fired_out
}

/// 发送系统通知（直接走 `notify-rust` 同步 API，拿得到真实投递结果）。
///
/// ⚠️ v1.3.0 修复（审查 G2）：不用 `tauri-plugin-notification` 的 `show()`——其桌面实现把
/// 投递丢进 `async_runtime::spawn` 并用 `let _ =` 丢弃结果、同步立即返回 `Ok(())`，
/// OS 层发送失败（Linux 无通知服务 / macOS 未授权 / Windows Toast 投递失败）前端永远
/// 收不到 Err，「发送失败降级应用内提示」与「测试提醒报失败」都会失效。
/// 这里复刻插件的平台差异处理（Windows AppUserModelID / macOS 应用标识）后**同步发送**。
pub fn show_os_notification(
    app: &tauri::AppHandle,
    title: &str,
    body: &str,
) -> Result<(), String> {
    let identifier = app.config().identifier.clone();
    #[cfg(windows)]
    // 仅「安装版」设置 AppUserModelID（target/debug|release 目录下不设，避免 Toast 注册失败）
    let set_app_id = {
        let exe = tauri::utils::platform::current_exe().map_err(|e| e.to_string())?;
        let exe_dir = exe
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let sep = std::path::MAIN_SEPARATOR;
        !(exe_dir.ends_with(&format!("{sep}target{sep}debug"))
            || exe_dir.ends_with(&format!("{sep}target{sep}release")))
    };
    let mut notification = notify_rust::Notification::new();
    notification.summary(title).body(body).auto_icon();
    #[cfg(windows)]
    if set_app_id {
        notification.app_id(&identifier);
    }
    #[cfg(target_os = "macos")]
    {
        // dev 模式下宿主是终端，通知身份借用 Terminal（与被移除插件的行为一致）。
        // v1.3.0（2026-12-28 CI 修复）：set_application 收 `&str`——终端借用分支
        // 不再 `.to_string()`，发布分支传 `identifier.as_str()`；原两处 E0308
        // （expected `&str`, found `String`）只在 macOS 目标暴露，Windows 门禁查不出。
        let ident: &str = if tauri::is_dev() {
            "com.apple.Terminal"
        } else {
            identifier.as_str()
        };
        let _ = notify_rust::set_application(ident);
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = &identifier;
    notification.show().map(|_| ()).map_err(|e| e.to_string())
}

/// 主窗口不可用时的 Rust 兜底文案（中文默认；正常路径由前端用 i18n 组文案）。
pub fn fallback_text(fired: &FiredReminder) -> (String, String) {
    let title = "使用提醒".to_string();
    let body = match fired.kind.as_str() {
        "daily_total_limit" => format!("今日累计使用已达 {} 分钟", fired.minutes),
        "app_daily_limit" => format!(
            "{} 今日已使用 {} 分钟",
            fired.app_name.as_deref().unwrap_or("当前应用"),
            fired.minutes
        ),
        "continuous_limit" => format!("已连续使用 {} 分钟，建议休息一下", fired.minutes),
        _ => format!("已使用 {} 分钟", fired.minutes),
    };
    (title, body)
}

/// 把一次触发投递给主窗口（前端组 i18n 文案）；投递失败则 Rust 直接发中文默认系统通知兜底。
pub fn dispatch_fired(app: &tauri::AppHandle, fired: &FiredReminder) {
    use tauri::Emitter;
    match app.emit_to("main", "reminder-fired", fired) {
        Ok(()) => {
            tracing::info!(
                rule_id = %fired.rule_id,
                kind = %fired.kind,
                minutes = fired.minutes,
                "使用提醒已触发，已投递主窗口"
            );
        }
        Err(err) => {
            let (title, body) = fallback_text(fired);
            tracing::warn!(
                error = %err,
                kind = %fired.kind,
                "提醒投递主窗口失败，改为 Rust 直接发送系统通知"
            );
            if let Err(e) = show_os_notification(app, &title, &body) {
                tracing::warn!(error = %e, "兜底系统通知发送失败");
            }
        }
    }
}

// ===== IPC 命令（v1.3.0 · P7-C，+3）=====

/// 读取使用提醒配置（读内存缓存，不查库）。
#[tauri::command]
pub fn reminder_get_config(state: tauri::State<'_, Arc<crate::AppState>>) -> ReminderConfig {
    current_config(&state)
}

/// 保存使用提醒配置：先校验，再落 `settings`，更新缓存并重置运行态（清空当日已触发与连续计时）。
#[tauri::command]
pub fn reminder_set_config(
    state: tauri::State<'_, Arc<crate::AppState>>,
    config: ReminderConfig,
) -> Result<(), String> {
    validate(&config)?;
    config.save(&state.db)?;
    *state
        .reminder_config
        .write()
        .unwrap_or_else(|e| e.into_inner()) = config;
    let mut rt = state
        .reminder_runtime
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    rt.reset_for_config_change();
    rt.persist_if_dirty(&state.db);
    Ok(())
}

/// 发送系统通知（前端 i18n 组好文案后调用；失败返回 Err，由前端降级为应用内提示）。
#[tauri::command]
pub fn reminder_show_notification(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    show_os_notification(&app, &title, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(kind: &str, minutes: u32) -> ReminderRule {
        ReminderRule {
            id: format!("r-{kind}-{minutes}"),
            kind: kind.to_string(),
            enabled: true,
            minutes,
            process_name: None,
            break_reset_minutes: None,
        }
    }

    fn cfg(rules: Vec<ReminderRule>) -> ReminderConfig {
        ReminderConfig {
            enabled: true,
            rules,
        }
    }

    fn snap(date: &str, total: i64) -> UsageSnapshot {
        UsageSnapshot {
            date: date.to_string(),
            total_seconds: total,
            per_app: HashMap::new(),
            active_process: None,
            active_seconds: 0,
        }
    }

    fn active(date: &str) -> UsageSnapshot {
        UsageSnapshot {
            date: date.to_string(),
            total_seconds: 0,
            per_app: HashMap::new(),
            active_process: Some("chrome.exe".to_string()),
            active_seconds: 0,
        }
    }

    /// 读某条连续规则的运行态（缺省空态），便于断言。
    fn cont(rt: &ReminderRuntime, id: &str) -> ContinuousState {
        rt.continuous.get(id).cloned().unwrap_or_default()
    }

    #[test]
    fn daily_total_limit_fires_once_then_resets_on_new_day() {
        let c = cfg(vec![rule("daily_total_limit", 30)]); // 1800s
        let mut rt = ReminderRuntime::default();
        let today = "2026-12-28";
        // 阈值前不触发
        assert!(step(&c, &mut rt, &snap(today, 1700), 2).is_empty());
        assert!(!rt.dirty || rt.date == today);
        // 恰好到阈值 + 含 active 增量跨过阈值 → 触发一次
        let mut near = snap(today, 1790);
        near.active_seconds = 10;
        let fired = step(&c, &mut rt, &near, 2);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].kind, "daily_total_limit");
        assert_eq!(fired[0].minutes, 30);
        assert!(fired[0].app_name.is_none());
        assert!(rt.dirty, "触发后应标记需要落盘");
        // 再拍不重复
        assert!(step(&c, &mut rt, &snap(today, 2000), 2).is_empty());
        // 跨天重置后可再触发
        let next = "2026-12-29";
        let fired = step(&c, &mut rt, &snap(next, 1800), 2);
        assert_eq!(fired.len(), 1);
        assert_eq!(rt.date, next);
    }

    #[test]
    fn daily_total_includes_active_seconds() {
        let c = cfg(vec![rule("daily_total_limit", 10)]); // 600s
        let mut rt = ReminderRuntime::default();
        let mut s = snap("2026-12-28", 500);
        s.active_seconds = 99;
        assert!(step(&c, &mut rt, &s, 2).is_empty());
        s.active_seconds = 100;
        assert_eq!(step(&c, &mut rt, &s, 2).len(), 1);
    }

    #[test]
    fn app_daily_limit_matches_process_and_counts_active_increment() {
        let mut r = rule("app_daily_limit", 10); // 600s
        r.process_name = Some("chrome.exe".to_string());
        let c = cfg(vec![r]);
        let mut rt = ReminderRuntime::default();
        let today = "2026-12-28";
        let mut s = snap(today, 9999); // 其他应用总量再大也不影响本规则
        s.per_app.insert("chrome.exe".to_string(), 300);
        s.per_app.insert("code.exe".to_string(), 5000);
        s.active_process = Some("chrome.exe".to_string());
        s.active_seconds = 200;
        assert!(step(&c, &mut rt, &s, 2).is_empty(), "300 + 200 < 600 不触发");
        s.active_seconds = 300;
        let fired = step(&c, &mut rt, &s, 2);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].app_name.as_deref(), Some("chrome.exe"));
        // 同规则当日不重复
        assert!(step(&c, &mut rt, &s, 2).is_empty());
    }

    #[test]
    fn app_daily_limit_ignores_other_active_app() {
        let mut r = rule("app_daily_limit", 5); // 300s
        r.process_name = Some("chrome.exe".to_string());
        let c = cfg(vec![r]);
        let mut rt = ReminderRuntime::default();
        let mut s = snap("2026-12-28", 0);
        s.per_app.insert("chrome.exe".to_string(), 100);
        s.active_process = Some("code.exe".to_string());
        s.active_seconds = 10000; // 别的应用在跑，不计入 chrome
        assert!(step(&c, &mut rt, &s, 2).is_empty());
    }

    #[test]
    fn continuous_limit_accumulates_only_when_active_and_notifies_once() {
        let mut r = rule("continuous_limit", 1); // 60s
        r.break_reset_minutes = Some(1); // 空闲 60s 重置
        let c = cfg(vec![r]);
        let mut rt = ReminderRuntime::default();
        let today = "2026-12-28";
        let s = active(today);
        // 连续 29 拍（58s）不触发
        for _ in 0..29 {
            assert!(step(&c, &mut rt, &s, 2).is_empty());
        }
        assert_eq!(cont(&rt, "r-continuous_limit-1").seconds, 58);
        // 第 30 拍（60s）触发
        let fired = step(&c, &mut rt, &s, 2);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].kind, "continuous_limit");
        // 同段继续使用不重复
        for _ in 0..10 {
            assert!(step(&c, &mut rt, &s, 2).is_empty());
        }
        assert!(cont(&rt, "r-continuous_limit-1").fired);
        // 空闲累计：未到 60s 不重置
        let idle = snap(today, 0);
        for _ in 0..29 {
            assert!(step(&c, &mut rt, &idle, 2).is_empty());
        }
        assert!(
            cont(&rt, "r-continuous_limit-1").fired,
            "空闲未满重置阈值前不归零"
        );
        // 第 30 拍空闲（60s）→ 连续计时归零并可再次触发
        assert!(step(&c, &mut rt, &idle, 2).is_empty());
        assert_eq!(cont(&rt, "r-continuous_limit-1").seconds, 0);
        assert!(!cont(&rt, "r-continuous_limit-1").fired);
        assert!(rt.dirty);
        // 重新连续 30 拍 → 再次触发
        for _ in 0..29 {
            step(&c, &mut rt, &s, 2);
        }
        assert_eq!(step(&c, &mut rt, &s, 2).len(), 1);
    }

    #[test]
    fn continuous_limit_uses_default_break_reset_of_five_minutes() {
        let c = cfg(vec![rule("continuous_limit", 2)]); // break_reset 缺省 5min = 300s
        assert_eq!(break_reset_seconds_of(&c.rules[0]), 300);
        let mut rt = ReminderRuntime::default();
        let today = "2026-12-28";
        let s = active(today);
        for _ in 0..60 {
            step(&c, &mut rt, &s, 2);
        }
        assert!(cont(&rt, "r-continuous_limit-2").fired);
        // 空闲 4 分钟（120 拍 *2s = 240s）不重置
        let idle = snap(today, 0);
        for _ in 0..120 {
            step(&c, &mut rt, &idle, 2);
        }
        assert!(cont(&rt, "r-continuous_limit-2").fired);
        // 再空闲 30 拍（60s，合计 300s）→ 重置
        for _ in 0..30 {
            step(&c, &mut rt, &idle, 2);
        }
        assert!(!cont(&rt, "r-continuous_limit-2").fired);
        assert_eq!(cont(&rt, "r-continuous_limit-2").seconds, 0);
    }

    #[test]
    fn multiple_continuous_rules_fire_independently() {
        // v1.3.0 审查 G3 回归：修复前全局 continuous_fired 让 1 分钟规则触发后
        // 屏蔽 2 分钟规则（后者在每段连续工作里都永远不会触发）。
        // 规则 1 休息重置 1 分钟、规则 2 缺省 5 分钟 → 空闲 1 分钟后只有规则 1 重置。
        let mut r1 = rule("continuous_limit", 1);
        r1.break_reset_minutes = Some(1);
        let c = cfg(vec![r1, rule("continuous_limit", 2)]);
        let mut rt = ReminderRuntime::default();
        let today = "2026-12-28";
        let s = active(today);
        // 连续 1 分钟：只有 1 分钟规则触发
        for _ in 0..29 {
            step(&c, &mut rt, &s, 2);
        }
        let fired = step(&c, &mut rt, &s, 2);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].minutes, 1);
        // 继续用到 2 分钟：2 分钟规则照常触发（修复前此拍必为空）
        for _ in 0..29 {
            step(&c, &mut rt, &s, 2);
        }
        let fired = step(&c, &mut rt, &s, 2);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].minutes, 2);
        assert!(cont(&rt, "r-continuous_limit-1").fired);
        assert!(cont(&rt, "r-continuous_limit-2").fired);
        // 空闲 1 分钟：1 分钟规则先重置，2 分钟规则（各自阈值）继续保留
        let idle = snap(today, 0);
        for _ in 0..30 {
            step(&c, &mut rt, &idle, 2);
        }
        assert!(!cont(&rt, "r-continuous_limit-1").fired);
        assert!(cont(&rt, "r-continuous_limit-2").fired);
    }

    #[test]
    fn legacy_runtime_state_loads_with_empty_continuous() {
        // 旧版 reminder_state 的全局 continuous_seconds / continuous_fired 字段
        // 应被 serde 忽略（等价于连续计时清零一次，最多多提醒一次）
        let old = r#"{"date":"2026-12-28","fired":["0:r:2026-12-28"],"continuous_seconds":66,"continuous_fired":true}"#;
        let rt: ReminderRuntime = serde_json::from_str(old).expect("旧版运行态应可解析");
        assert_eq!(rt.date, "2026-12-28");
        assert!(rt.fired.contains("0:r:2026-12-28"));
        assert!(rt.continuous.is_empty(), "旧全局字段被忽略");
    }

    #[test]
    fn disabled_config_never_fires_or_accumulates() {
        let mut c = cfg(vec![rule("daily_total_limit", 1)]);
        c.enabled = false;
        let mut rt = ReminderRuntime::default();
        let today = "2026-12-28";
        let s = active(today);
        for _ in 0..50 {
            assert!(step(&c, &mut rt, &s, 2).is_empty());
        }
        assert!(rt.continuous.is_empty());
        // 关闭时仍会处理跨天
        assert_eq!(rt.date, today);
    }

    #[test]
    fn date_change_clears_fired_and_continuous_state() {
        let c = cfg(vec![rule("continuous_limit", 1), rule("daily_total_limit", 10)]);
        let mut rt = ReminderRuntime {
            date: "2026-12-27".to_string(),
            fired: HashSet::from(["old-key".to_string()]),
            continuous: HashMap::from([(
                "r-continuous_limit-1".to_string(),
                ContinuousState {
                    seconds: 40,
                    fired: true,
                },
            )]),
            idle_seconds: 10,
            dirty: false,
        };
        let s = snap("2026-12-28", 0);
        assert!(step(&c, &mut rt, &s, 2).is_empty());
        assert_eq!(rt.date, "2026-12-28");
        assert!(rt.fired.is_empty());
        assert!(rt.continuous.is_empty());
        // 跨天当拍先把期间归零，随后本拍无 active 正常累计 1 拍空闲（dt=2）
        assert_eq!(rt.idle_seconds, 2);
        assert!(rt.dirty, "跨天清理后应落盘");
    }

    #[test]
    fn config_change_resets_runtime_state() {
        let mut rt = ReminderRuntime {
            date: "2026-12-28".to_string(),
            fired: HashSet::from(["k".to_string()]),
            continuous: HashMap::from([(
                "c1".to_string(),
                ContinuousState {
                    seconds: 120,
                    fired: true,
                },
            )]),
            idle_seconds: 4,
            dirty: false,
        };
        rt.reset_for_config_change();
        assert!(rt.fired.is_empty());
        assert!(rt.continuous.is_empty());
        assert_eq!(rt.idle_seconds, 0);
        assert!(rt.dirty);
    }

    #[test]
    fn validate_rejects_bad_rules_with_rule_index() {
        let ok = cfg(vec![
            rule("daily_total_limit", 60),
            {
                let mut r = rule("app_daily_limit", 30);
                r.process_name = Some("chrome.exe".into());
                r
            },
            {
                let mut r = rule("continuous_limit", 45);
                r.break_reset_minutes = Some(10);
                r
            },
        ]);
        assert!(validate(&ok).is_ok());

        let err = validate(&cfg(vec![rule("daily_total_limit", 0)])).expect_err("minutes=0 必须拒绝");
        assert!(err.contains("第 1 条"), "错误应带规则序号: {err}");

        let err = validate(&cfg(vec![rule("unknown_kind", 10)])).expect_err("非法类型必须拒绝");
        assert!(err.contains("不支持的类型"));

        let err = validate(&cfg(vec![
            rule("daily_total_limit", 10),
            rule("app_daily_limit", 10),
        ]))
        .expect_err("单应用规则缺 process_name 必须拒绝");
        assert!(err.contains("第 2 条") && err.contains("必须指定应用"), "{err}");

        let err = validate(&cfg(vec![{
            let mut r = rule("continuous_limit", 10);
            r.break_reset_minutes = Some(0);
            r
        }]))
        .expect_err("break_reset_minutes=0 必须拒绝");
        assert!(err.contains("休息重置时间"));
    }

    #[test]
    fn config_and_runtime_serialization_roundtrip() {
        // 缺字段配置 → serde 默认
        let parsed: ReminderConfig = serde_json::from_str("{}").expect("空对象应可解析");
        assert!(!parsed.enabled);
        assert!(parsed.rules.is_empty());
        let parsed: ReminderConfig =
            serde_json::from_str(r#"{"rules":[{"kind":"app_daily_limit"}]}"#).expect("缺字段规则");
        assert_eq!(parsed.rules[0].kind, "app_daily_limit");
        assert!(parsed.rules[0].enabled);
        assert_eq!(parsed.rules[0].minutes, 30);
        // 运行态往返：dirty / idle_seconds 不落盘
        let mut rt = ReminderRuntime {
            date: "2026-12-28".to_string(),
            fired: HashSet::from(["1:abc:2026-12-28".to_string()]),
            continuous: HashMap::from([(
                "c1".to_string(),
                ContinuousState {
                    seconds: 66,
                    fired: true,
                },
            )]),
            idle_seconds: 12,
            dirty: true,
        };
        let json = serde_json::to_string(&rt).expect("序列化");
        assert!(!json.contains("idle_seconds") && !json.contains("dirty"));
        let back: ReminderRuntime = serde_json::from_str(&json).expect("反序列化");
        assert_eq!(back.date, rt.date);
        assert!(back.fired.contains("1:abc:2026-12-28"));
        assert_eq!(back.continuous["c1"].seconds, 66);
        assert!(back.continuous["c1"].fired);
        assert_eq!(back.idle_seconds, 0, "内存字段不持久化");
        assert!(!back.dirty);
        // 触发后标记 dirty 便于调用方持久化
        rt.dirty = false;
        let c = cfg(vec![rule("daily_total_limit", 1)]);
        let fired = step(&c, &mut rt, &snap("2026-12-28", 60), 2);
        assert_eq!(fired.len(), 1);
        assert!(rt.dirty);
    }

    #[test]
    fn settings_roundtrip_for_config_and_runtime() {
        let dir = std::env::temp_dir().join(format!(
            "screentime-reminder-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = AppDb::open(&dir).expect("创建临时库");
        // 缺键 → 默认关闭
        let loaded = ReminderConfig::load(&db);
        assert!(!loaded.enabled);
        assert!(loaded.rules.is_empty());
        let rt = ReminderRuntime::load(&db);
        assert!(rt.date.is_empty() && rt.fired.is_empty() && rt.continuous.is_empty());
        // 保存配置并重读
        let mut r = rule("app_daily_limit", 20);
        r.process_name = Some("chrome.exe".into());
        let saved = cfg(vec![r]);
        saved.save(&db).expect("保存提醒配置");
        let loaded = ReminderConfig::load(&db);
        assert!(loaded.enabled);
        assert_eq!(loaded.rules.len(), 1);
        assert_eq!(loaded.rules[0].process_name.as_deref(), Some("chrome.exe"));
        // 运行态：dirty 时落盘，重读保留已触发集合（重启当天不重复）
        let mut rt = ReminderRuntime {
            date: "2026-12-28".to_string(),
            fired: HashSet::from(["0:r:2026-12-28".to_string()]),
            continuous: HashMap::from([(
                "c1".to_string(),
                ContinuousState {
                    seconds: 30,
                    fired: false,
                },
            )]),
            idle_seconds: 5,
            dirty: true,
        };
        rt.persist_if_dirty(&db);
        assert!(!rt.dirty);
        let reloaded = ReminderRuntime::load(&db);
        assert_eq!(reloaded.date, "2026-12-28");
        assert!(reloaded.fired.contains("0:r:2026-12-28"));
        assert_eq!(reloaded.continuous["c1"].seconds, 30);
        assert_eq!(reloaded.idle_seconds, 0);
        // 脏 JSON → 回退默认，不 panic
        db.set_setting(SETTINGS_KEY, "{bad").expect("写入脏配置");
        assert!(!ReminderConfig::load(&db).enabled);
        db.set_setting(STATE_KEY, "{bad").expect("写入脏运行态");
        let rt = ReminderRuntime::load(&db);
        assert!(rt.fired.is_empty());
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fallback_text_covers_all_kinds() {
        let f = FiredReminder {
            rule_id: "r1".into(),
            kind: "daily_total_limit".into(),
            minutes: 120,
            app_name: None,
            date: "2026-12-28".into(),
        };
        let (title, body) = fallback_text(&f);
        assert_eq!(title, "使用提醒");
        assert!(body.contains("120"));
        let f = FiredReminder {
            kind: "app_daily_limit".into(),
            app_name: Some("chrome.exe".into()),
            ..f
        };
        let (_, body) = fallback_text(&f);
        assert!(body.contains("chrome.exe"));
        let f = FiredReminder {
            kind: "continuous_limit".into(),
            minutes: 45,
            ..f
        };
        let (_, body) = fallback_text(&f);
        assert!(body.contains("45"));
    }
}
