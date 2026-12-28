//! db/models.rs
//! IPC 与导出用的数据传输对象（DTO）集合——后端返回给前端 / 写入备份 JSON 的结构体定义。
//!
//! 约定：
//! - 这些结构体**只做序列化**（`#[derive(Serialize)]`），不参与数据库表映射；
//!   数据库实体与 SQL 在 `db/mod.rs`，命令层在 `commands.rs`。
//! - 字段命名沿用 DB/API 的 `snake_case`（见 CONVENTIONS-screentime-pro.md 四层命名），
//!   由全局拦截器约定透传，**勿改成 camelCase**。
//! - `ExportBundle` 三件套（`ExportApp` / `ExportSession` / `ExportBundle`）是备份 JSON 的
//!   对外契约，字段增删需同步 `commands::import_data` 的解析逻辑与 `docs/`。
//! - `MetricsOut` 的百分比字段是 **0.0~1.0 分数**，前端展示须 ×100（见 metrics.rs 教训）。
//!
//! 修改历史：
//!   - 2026-07-08 @v0.2.0: 新增 - 定义 IPC 与备份导出 DTO，统一 snake_case 数据契约。
//!   - 2026-11-03 @v1.2.12: 新增 - 备份包增加可选桌宠状态，保持旧备份兼容。
//!   - 2026-12-28 @v1.3.0: 新增 - P7-C `AppRankingOut` 补 `process_name`（使用提醒的应用选择器用）；
//!     不新增 IPC，字段为向后兼容的追加。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct DailySummaryOut {
    pub date: String,
    pub total_seconds: i64,
    pub app_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DayCategoryOut {
    pub date: String,
    pub category_id: String,
    pub total_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HourlyBucketOut {
    pub hour: u32,
    pub category_id: String,
    pub total_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppRankingOut {
    pub app_id: i64,
    pub app_name: String,
    /// v1.3.0（P7-C）：进程名（使用提醒「单应用每日上限」的应用选择器需要绑定 process_name）
    pub process_name: String,
    pub category_id: String,
    pub total_seconds: i64,
    pub session_count: i64,
    pub icon_base64: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryOut {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OverviewOut {
    pub date: String,
    pub total_seconds: i64,
    pub app_count: i64,
    pub most_used_app: Option<String>,
    pub most_used_seconds: i64,
    pub pickup_count: i64,
    pub avg_daily_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MonthSummaryOut {
    pub year: i32,
    pub month: i32,
    pub total_seconds: i64,
    pub active_days: i64,
    pub days_in_month: i64,
    pub avg_daily_seconds: i64,
    pub top_app: Option<String>,
    pub top_app_seconds: i64,
    pub busiest_date: Option<String>,
    pub busiest_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CurrentForegroundOut {
    pub name: String,
    pub process_name: String,
    pub category_id: String,
    pub idle_seconds: u64,
    pub tracking: bool,
    pub window_title: Option<String>,
    pub bundle_id: Option<String>,
    pub session_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportResult {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct RuleOut {
    pub id: i64,
    pub field: String,
    pub match_type: String,
    pub pattern: String,
    pub category_id: String,
    pub priority: i64,
    pub enabled: bool,
}

/// 分类规则分页结果；页码已按过滤后的总数收敛到有效范围。
#[derive(Debug, Clone, Serialize)]
pub struct RulePageOut {
    pub items: Vec<RuleOut>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PermissionStatus {
    pub accessibility: bool,
    pub screen_capture: bool,
    /// macOS「输入监控」是否已放行。非 macOS 恒为 false（该 OS 没有这一层授权，前端不展示）。
    pub input_monitoring: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategorySeconds {
    pub category_id: String,
    pub total_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppSeconds {
    pub app_name: String,
    pub category_id: String,
    pub total_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeriodDay {
    pub date: String,
    pub total_seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeriodStat {
    pub label: String,
    pub total_seconds: i64,
    pub app_count: i64,
    pub by_category: Vec<CategorySeconds>,
    pub top_apps: Vec<AppSeconds>,
    pub daily: Vec<PeriodDay>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrendsOut {
    pub period: String,
    pub anchor: String,
    pub current_from: String,
    pub current_to: String,
    pub prev_from: String,
    pub prev_to: String,
    pub current: PeriodStat,
    pub prev: PeriodStat,
    pub yoy: Option<PeriodStat>,
    pub delta_total_pct: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyCountOut {
    pub key_id: i32,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyboardDay {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyboardSummaryOut {
    pub status: String,
    pub total_count: i64,
    pub daily_average: i64,
    pub top_key: Option<KeyCountOut>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyboardStatsOut {
    pub status: String,
    /// 回显请求周期，前端据此决定柱图形态（day 画 Top 10，week/month 画每日序列），
    /// 不再靠 anchor 字符串长度反推。
    pub period: String,
    pub anchor: String,
    pub current_from: String,
    pub current_to: String,
    pub prev_from: String,
    pub prev_to: String,
    pub total_count: i64,
    pub prev_total_count: i64,
    pub delta_pct: f64,
    pub daily: Vec<KeyboardDay>,
    pub keys: Vec<KeyCountOut>,
    /// 进程内最近按下的键位与序号，只用于热力图闪烁；未采集到时为 null。
    pub last_key_id: Option<i32>,
    pub last_key_seq: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyboardConfigOut {
    pub enabled: bool,
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SettingsOut {
    pub device_id: String,
    pub device_name: String,
    pub idle_threshold: u64,
    pub data_retention_days: u32,
    pub sample_interval: u64,
    pub autostart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportApp {
    pub name: String,
    pub process_name: String,
    pub exe_path: Option<String>,
    pub category_id: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSession {
    pub app_process: String,
    pub app_platform: String,
    pub start_at: String,
    pub end_at: String,
    pub duration_seconds: i64,
    pub date: String,
    pub window_title: Option<String>,
    pub device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportKeyUsage {
    pub device: String,
    pub date: String,
    pub key_id: i32,
    pub count: i64,
    /// 行级快照时间；旧备份缺省为 0，不得覆盖已有新计数。
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportBundle {
    pub version: u32,
    pub exported_at: String,
    pub devices: std::collections::HashMap<String, String>,
    pub apps: Vec<ExportApp>,
    pub sessions: Vec<ExportSession>,
    #[serde(default)]
    pub key_usage: Vec<ExportKeyUsage>,
}

/// v1.3.0（P7-D）：CSV 导出的会话明细行（`export_csv(scope="sessions")` 用）。
/// 只在后端拼 CSV，不序列化给前端。
#[derive(Debug, Clone)]
pub struct CsvSessionRow {
    pub date: String,
    pub start_at: String,
    pub end_at: String,
    pub duration_seconds: i64,
    pub app_name: String,
    pub process_name: String,
    pub category_id: String,
    pub device: String,
    pub window_title: Option<String>,
}

/// v1.3.0（P7-D）：CSV 导出的日汇总行（`export_csv(scope="daily")` 用）。
#[derive(Debug, Clone)]
pub struct CsvDailyRow {
    pub date: String,
    pub app_name: String,
    pub process_name: String,
    pub category_id: String,
    pub device: String,
    pub total_seconds: i64,
    pub session_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetricsOut {
    #[serde(default)]
    pub disk_volumes: Vec<crate::system_load::platform::DiskVolume>,
    pub supported: bool,
    pub enabled: bool,
    pub cpu_usage: f32,
    pub memory_usage: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub disk_usage: f32,
    pub disk_used_bytes: u64,
    pub disk_total_bytes: u64,
    // v0.7.6 新增：网络速率
    pub net_rx_bps: f64,
    pub net_tx_bps: f64,
}

/// v0.8.0（2026-09-16）：截图历史条目。
///
/// 图片本体落在 `<app_data_dir>/screenshots/`，本表只存索引（保持 DB 轻量）。
/// 字段名即 IPC 返回值（Tauri v2 不转换返回值），前端按 snake_case 读取。
#[derive(Debug, Clone, Serialize)]
pub struct ScreenshotOut {
    pub id: i64,
    pub file_name: String,
    pub width: u32,
    pub height: u32,
    pub bytes: i64,
    pub created_at: String,
}
