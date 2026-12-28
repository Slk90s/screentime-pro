/**
 * 设计思路：集中定义 Rust DTO 的 TypeScript 镜像，IPC 返回值保持 snake_case，统一前后端字段口径。
 * 修改历史：
 *   2026-12-26 @v1.3.0: 新增 - P7-B 窗口标题脱敏配置镜像（TitleMaskConfig / TitleMaskRule）。
 *   2026-11-03 @v1.2.12: 新增 - 补充文件头设计说明与修改历史。
 */
// Rust DTO 的 TypeScript 镜像；IPC 返回值保持 snake_case。

export interface DailySummaryOut {
  date: string;
  total_seconds: number;
  app_count: number;
}

export interface DayCategoryOut {
  date: string;
  category_id: string;
  total_seconds: number;
}

export interface HourlyBucketOut {
  hour: number;
  category_id: string;
  total_seconds: number;
}

export interface AppRankingOut {
  app_id: number;
  app_name: string;
  /** v1.3.0（P7-C）：进程名（使用提醒「单应用每日上限」选择器绑定 process_name 用） */
  process_name: string;
  category_id: string;
  total_seconds: number;
  session_count: number;
  icon_base64?: string | null;
}

export interface CategoryOut {
  id: string;
  name: string;
  color: string;
}

export interface OverviewOut {
  date: string;
  total_seconds: number;
  app_count: number;
  most_used_app?: string | null;
  most_used_seconds: number;
  pickup_count: number;
  avg_daily_seconds?: number;
}

export interface MonthSummaryOut {
  year: number;
  month: number;
  total_seconds: number;
  active_days: number;
  days_in_month: number;
  avg_daily_seconds: number;
  top_app?: string | null;
  top_app_seconds: number;
  busiest_date?: string | null;
  busiest_seconds: number;
}

export interface CurrentForegroundOut {
  name: string;
  process_name: string;
  category_id: string;
  idle_seconds: number;
  tracking: boolean;
  window_title?: string | null;
  bundle_id?: string | null;
  session_seconds: number;
}

export interface ExportResult {
  path: string;
}

export interface BackupConfig {
  enabled: boolean;
  path: string;
  keep_days: number;
  last_date: string;
}

export interface PermissionStatus {
  accessibility: boolean;
  screen_capture: boolean;
  /** 仅 macOS 有意义；其余平台恒为 false（该 OS 没有这层授权）。 */
  input_monitoring: boolean;
}

export interface Webview2Status {
  os: string;
  available: boolean;
  version: string;
  hint: string;
}

export interface UpdateInfo {
  current: string;
  latest: string;
  has_update: boolean;
  url: string;
  notes: string;
}

/**
 * 自动检查更新的结果（v1.2.4）。
 *
 * `has_update` 为 false 时有三种情况，前端**无需区分**——它们对用户表现一致：
 * 已是最新 / 检查失败（静默）/ 该版本已被用户点过关闭。
 * 需要「明确结论」的场景走 `checkUpdate()`（设置页手动按钮），它会对失败返回错误。
 */
export interface AutoUpdateInfo {
  has_update: boolean;
  current: string;
  latest: string;
  url: string;
}

export interface DeviceStats {
  device_id: string;
  device_name: string;
  total_seconds: number;
  session_count: number;
  earliest_date: string;
  latest_date: string;
}

export interface RuleOut {
  id: number;
  field: string;
  match_type: string;
  pattern: string;
  category_id: string;
  priority: number;
  enabled: boolean;
}

export type KeyboardStatus = "ready" | "disabled" | "permission_required" | "unsupported";
export type TrendsPeriod = "day" | "week" | "month";
export interface KeyCountOut {
  key_id: number;
  count: number;
}
export interface KeyboardDay {
  date: string;
  count: number;
}
export interface KeyboardSummaryOut {
  status: KeyboardStatus;
  total_count: number;
  daily_average: number;
  top_key: KeyCountOut | null;
}
export interface KeyboardStatsOut {
  status: KeyboardStatus;
  period: TrendsPeriod;
  anchor: string;
  current_from: string;
  current_to: string;
  prev_from: string;
  prev_to: string;
  total_count: number;
  prev_total_count: number;
  delta_pct: number;
  daily: KeyboardDay[];
  keys: KeyCountOut[];
  /** 进程内最近一次按下的键位与序号，仅用于热力图闪烁；重启即清零。 */
  last_key_id: number | null;
  last_key_seq: number | null;
}
export interface KeyboardConfigOut {
  enabled: boolean;
  status: KeyboardStatus;
  reason: string | null;
}

export interface RulePageOut {
  items: RuleOut[];
  total: number;
  page: number;
  page_size: number;
}

export interface CategorySeconds {
  category_id: string;
  total_seconds: number;
}
export interface AppSeconds {
  app_name: string;
  category_id: string;
  total_seconds: number;
}
export interface PeriodDay {
  date: string;
  total_seconds: number;
}
export interface PeriodStat {
  label: string;
  total_seconds: number;
  app_count: number;
  by_category: CategorySeconds[];
  top_apps: AppSeconds[];
  daily: PeriodDay[];
}
export interface TrendsOut {
  period: string;
  anchor: string;
  current_from: string;
  current_to: string;
  prev_from: string;
  prev_to: string;
  current: PeriodStat;
  prev: PeriodStat;
  yoy?: PeriodStat | null;
  delta_total_pct: number;
}

export interface DeviceInfo {
  id: string;
  name: string;
}
export interface SettingsOut {
  device_id: string;
  device_name: string;
  idle_threshold: number;
  data_retention_days: number;
  sample_interval: number;
  autostart: boolean;
}

// ===== 备份 JSON 结构（后端 ExportBundle serde 对应；前端 Settings 备份导入按
// 字符串透传给 Rust 解析，不在 TS 侧解构，故仅保留 ExportResult）=====

// ===== v0.7.6：状态栏配置（取代 v0.7.5 单字段 metrics_enabled）=====

export interface StatusBarConfig {
  enabled: boolean;
  show_cpu: boolean;
  show_mem: boolean;
  // v0.7.7（2026-09-10）：磁盘占用开关（三平台均已支持采样，默认关）
  show_disk: boolean;
  show_net: boolean;
  // v0.7.6（2026-09-10）：悬浮指标条独立开关（与托盘状态栏总开关互不依赖）
  float_enabled: boolean;
  // v0.8.2（2026-09-17）：截图总开关透传（浮窗尾部截图按钮的显隐依据；
  // 权威源是 screenshot 模块配置，本字段只读不回写）
  screenshot_enabled: boolean;
  // v1.2.2（2026-10-21）：悬浮窗液态玻璃开关。macOS 使用系统材质，
  // Windows 使用纯 CSS 高透光（无系统模糊）；高度 36 → 44px 胶囊形。
  // 能力不足的平台由 `FloatGlassSupport.supported` 判定，设置页据此置灰。
  float_glass: boolean;
}

// ===== v1.2.2（2026-10-21）：悬浮窗液态玻璃能力探测 =====

/**
 * `float_glass_support` 命令返回体（与 Rust `float_glass::FloatGlassSupport`
 * 一一对应，结构体字段名 snake_case 原样返回，Tauri v2 不做驼峰转换）。
 */
export interface FloatGlassSupport {
  /** 当前系统能否给出「半透明 + 背景模糊」材质（false 时设置页开关置灰） */
  supported: boolean;
  /** 实际可用的最高档位 */
  tier: FloatGlassTier;
  /** 能力说明 / 不支持原因（直接用作开关的 tooltip） */
  reason: string;
  /**
   * v1.2.8：本次是否**真的**应用了系统背景模糊（≠ 能力上支持）。
   *
   * 与 `supported` 的区别（别混用）：
   * - `supported` 决定"开关能不能点"；
   * - `native_blur` 决定"配色用哪一档"。
   *
   * 当前事实：macOS 全档位 true；Windows 报 tier=acrylic 但 **false**
   * （DWM backdrop 对无边框窗口不透光，已在 Rust 侧刻意停用）。
   * 详见 `src-tauri/src/float_glass.rs` 的 `GlassTier::native_blur()`。
   */
  native_blur: boolean;
  /**
   * v1.2.8：材质透光程度（0.0~1.0），供细分压暗强度。
   *
   * 为什么 `native_blur` 不够：`liquid`（macOS 26 的 NSGlassEffectView `Clear`
   * 样式）与 `vibrancy`（macOS 15 的 NSVisualEffectView `UnderWindowBackground`）
   * 都是真模糊，`native_blur` 都是 true，但**透光量差别很大** ——
   * `Clear` 是 Apple 官方最清透的样式（系统底色遮蔽最少），同样压暗系数下
   * 文字对比度会比 15 上更低。**越清透的材质越需要压暗**。
   *
   * ⚠️ 前端当前**尚未消费**此字段（v1.2.8 行为不变，只先如实上报）。
   * 待 macOS 26 真机验证对比度后再据此分档，避免无实测数据时瞎调。
   * 详见 `src-tauri/src/float_glass.rs` 的 `GlassTier::translucency()`。
   */
  translucency: number;
}

/**
 * 材质档位：
 * - `liquid`   macOS 26+ 系统液态玻璃（半透明 + 模糊 + 真实折射）
 * - `vibrancy` macOS < 26 NSVisualEffectView（半透明 + 模糊，无折射）
 * - `acrylic`  Windows 纯 CSS 高透光（无系统模糊；保留既有 tier 名称）
 * - `none`     Linux / 过老系统（不支持）
 */
export type FloatGlassTier = "liquid" | "vibrancy" | "acrylic" | "none";

// ===== v0.7.5 / v0.7.6：状态栏系统指标 =====

export interface DiskVolume {
  mount: string;
  total_bytes: number;
  used_bytes: number;
  avail_bytes: number;
  is_system: boolean;
}

export interface MetricsOut {
  supported: boolean;
  enabled: boolean;
  cpu_usage: number;
  memory_usage: number;
  memory_used_bytes: number;
  memory_total_bytes: number;
  disk_usage: number;
  disk_used_bytes: number;
  disk_total_bytes: number;
  disk_volumes?: DiskVolume[];
  // v0.7.6 新增：网络速率（bytes/sec）
  net_rx_bps: number;
  net_tx_bps: number;
}

// ===== 悬浮窗网络详情：原生链路 + 可选质量探测 =====

export type NetworkLink = "up" | "down" | "unknown";
export type NetworkMedium = "ethernet" | "wifi" | "vpn" | "other" | "unknown";
export type NetworkTunnel =
  | "not_applicable"
  | "tun"
  | "tap"
  | "wireguard"
  | "ppp"
  | "other"
  | "unknown";
export type NetworkBand = "not_applicable" | "ghz24" | "ghz5" | "ghz6" | "other" | "unknown";
export type NetworkInternet = "disabled" | "checking" | "online" | "unreachable" | "stale";

export interface NetworkStatusOut {
  link: NetworkLink;
  medium: NetworkMedium;
  band: NetworkBand;
  vpn: boolean;
  /** 系统代理（HTTP/SOCKS/PAC）是否开启；与 TUN 隧道无关，可发现仅改系统代理的代理工具。 */
  proxy: boolean;
  /** VPN 出口下可可靠关联的物理介质；无法关联时为 null。 */
  physical_medium: NetworkMedium | null;
  tunnel: NetworkTunnel;
  /** 默认路由出口的本机地址，不是公网 IP。 */
  local_ip: string | null;
  internet: NetworkInternet;
  latency_p50_ms: number | null;
  latency_p95_ms: number | null;
  jitter_ms: number | null;
  failure_pct: number | null;
  /** 系统 ping 实测丢包率；不可用或权限不足时为 null。 */
  packet_loss_pct: number | null;
  attempts: number;
  successes: number;
  sampled_at_ms: number;
  /** 仅在独立公网信息开关开启时由 ipinfo.io 查询。 */
  public_ip: string | null;
  region: string | null;
}

/** 质量探测与公网 IP/地区查询分别 opt-in；刻意不属于 StatusBarConfig。 */
export interface NetworkProbeConfig {
  enabled: boolean;
  public_ip_enabled: boolean;
}

// ===== v0.8.0（2026-09-16）：屏幕截图 =====

/** 截图配置（字段名与 Rust `ScreenshotConfig` 一致，Tauri v2 不转换结构体字段名） */
export interface ScreenshotConfig {
  enabled: boolean;
  /** 全局快捷键（global-hotkey 语法，如 CmdOrCtrl+Shift+A） */
  shortcut: string;
  /** 确认时同时落盘归档 */
  auto_save: boolean;
  corner_radius: number;
  /** 历史 FIFO 上限 */
  max_count: number;
  /**
   * 取字引擎（v0.9.0）：`system` = 系统内置（WinRT）/ `enhanced` = PaddleOCR-ONNX 本地模型。
   * Rust 侧读侧有兜底：未知值一律回 `system`，所以这里即使拿到脏值也不会让取字不可用。
   */
  ocr_engine: OcrEngineKind;
}

/** 取字引擎类型（与 Rust `ocr_engine::EngineKind` 对齐） */
export type OcrEngineKind = "system" | "enhanced";

/**
 * 取字引擎信息（Rust `screenshot::ocr_engine::EngineInfo`）。
 * 设置页用它决定「增强」选项是否可选、以及显示随包体积。
 */
export interface OcrEngineInfo {
  /** 当前选中的引擎 */
  kind: OcrEngineKind;
  /** 标准引擎在本平台是否可用（Windows = WinRT；macOS = Vision；Linux 暂无） */
  system_available: boolean;
  /** 标准引擎的具体实现（"winrt" / "vision"；无系统引擎时为空串） */
  system_engine: "winrt" | "vision" | "";
  /** 增强引擎是否可用（运行库 + 模型齐备，选了就能直接用） */
  enhanced_ready: boolean;
  /**
   * 增强引擎**模型**是否齐备（三端随包；false = 安装不完整）。
   * 这是「增强」选项能否被选中的判据 —— 不要用 enhanced_ready，见下。
   */
  enhanced_models_ready: boolean;
  /**
   * 增强引擎**运行库**是否就绪。
   *
   * ⚠️ macOS / Linux 的运行库**不随包**，缺失是正常初始状态（首次使用后台下载）。
   * 若拿 `enhanced_ready`（= 运行库 && 模型）当「可选中」判据，mac 用户会死锁：
   * 运行库没下载 → 选项置灰 → 而下载只在选中后才触发 → 永远选不中。
   */
  enhanced_runtime_ready: boolean;
  /** 运行库绝对路径（缺失为 null，便于排障） */
  ort_lib: string | null;
  /** 模型目录（缺失为 null） */
  models_dir: string | null;
  /** 增强引擎随包体积（MB） */
  enhanced_size_mb: number;
}

/**
 * 保存截图配置后的**快捷键真实注册结果**（Rust `screenshot::ApplyResult`）。
 * 初版 setConfig 无论成败都返回 true，导致「填了被占用的组合 → 界面说成功、
 * 快捷键其实是死的」；现在失败原因会带回来给设置页提示。
 */
export interface ShortcutApplyResult {
  applied: boolean;
  shortcut: string;
  error: string | null;
}

/** 遮罩窗收到「本次截图就绪」时的元信息（整屏图另由 screenshot_frame 拉取） */
export interface CaptureReadyPayload {
  /**
   * 本轮截图序号（自 1 起严格递增）。
   * 相同 = 同一帧的重复投递（事件 + 主动拉取）→ 丢弃；
   * 更大 = 遮罩窗开着时又触发了一次新截图 → 必须重开一轮，
   * 否则会继续显示上一轮的冻结帧，而取字/导出裁的已经是新图。
   */
  seq: number;
  width: number;
  height: number;
  physical_width: number;
  physical_height: number;
  scale_factor: number;
  default_radius: number;
}

/** 截图历史条目（图片本体在 screenshots/ 目录，此处只有索引） */
export interface ScreenshotOut {
  id: number;
  file_name: string;
  width: number;
  height: number;
  bytes: number;
  created_at: string;
}

/** 截图提交结果 */
export interface ScreenshotResult {
  id: number | null;
  file_name: string | null;
  path: string | null;
  width: number;
  height: number;
  copied: boolean;
  saved: boolean;
}

// ===== v1.3.0（P7-A2）：贴图钉住（口径① 钉住桌面）=====
/** 贴图窗一次性载荷（Rust `PinPayload`，字段 snake_case 原样序列化） */
export interface PinPayload {
  /** `data:image/png;base64,...` */
  data_url: string;
  /** 逻辑宽高（CSS px，= 截图选区逻辑尺寸） */
  width: number;
  height: number;
}

/** 取字（本地离线 OCR）结果 */
export interface OcrOut {
  /** 识别出的完整文本，多行以 \n 分隔 */
  text: string;
  /** 参与识别的图像尺寸（物理像素） */
  width: number;
  height: number;
  /** 本次生效的识别语言标签（如 zh-Hans-CN）；增强引擎为 PP-OCR 的 `ch` */
  language: string | null;
  /** 本次真正生效的引擎：system（系统内置）/ enhanced（PaddleOCR-ONNX） */
  engine: OcrEngineKind;
  /** 识别出的行数（增强引擎按行输出；标准引擎只有整段文本，为 0） */
  lines: number;
}

// ===== v1.3.0（P7-B）：窗口标题脱敏规则 =====

/** 匹配方式（与后端 title_mask / classifier 同一套语义，忽略大小写） */
export type TitleMaskMatchType = "contains" | "equals" | "prefix" | "suffix" | "regex";
/** 处理方式：hide = 整段隐藏为占位；redact = 命中片段替换为 *** */
export type TitleMaskAction = "hide" | "redact";

export interface TitleMaskRule {
  id: string;
  match_type: TitleMaskMatchType;
  pattern: string;
  action: TitleMaskAction;
  enabled: boolean;
}

export interface TitleMaskConfig {
  enabled: boolean;
  rules: TitleMaskRule[];
}

// ===== v1.3.0（P7-C）：使用提醒通知 =====

/** 提醒规则类型：每日总时长上限 / 单应用每日上限 / 连续使用休息 */
export type ReminderKind = "daily_total_limit" | "app_daily_limit" | "continuous_limit";

export interface ReminderRule {
  id: string;
  kind: ReminderKind;
  enabled: boolean;
  /** 阈值分钟数（>0） */
  minutes: number;
  /** 仅 app_daily_limit：目标应用进程名 */
  process_name?: string | null;
  /** 仅 continuous_limit：空闲多久算一次休息重置（缺省 5 分钟） */
  break_reset_minutes?: number | null;
}

export interface ReminderConfig {
  enabled: boolean;
  rules: ReminderRule[];
}

/** Rust `reminder-fired` 事件负载（kebab/snake 与 Rust 结构体一致） */
export interface FiredReminder {
  rule_id: string;
  kind: string;
  minutes: number;
  app_name?: string | null;
  date: string;
}
