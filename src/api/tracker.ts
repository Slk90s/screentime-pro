/**
 * tracker.ts
 * 设计思路：前端与 Rust 后端的通信封装。双模运行——Tauri 内通过 `invoke` 调用真实 Rust 命令，
 * 普通浏览器内（仅看 UI / 调试）自动走 `mock` 假数据，使前端可脱离 Rust 编译单独预览。
 * 修改历史：
 *   2026-12-26 @v1.3.0: 新增 - P7-B 窗口标题脱敏配置 API（getTitleMaskConfig / setTitleMaskConfig）。
 *   2026-11-03 @v1.2.12: 新增 - 清理无消费者命令并透传多盘字段。
 */

import { invoke } from "@tauri-apps/api/core";
import type {
  AppRankingOut,
  CategoryOut,
  CurrentForegroundOut,
  DailySummaryOut,
  DayCategoryOut,
  DeviceInfo,
  DeviceStats,
  DiskVolume,
  ExportResult,
  HourlyBucketOut,
  MetricsOut,
  MonthSummaryOut,
  NetworkProbeConfig,
  NetworkStatusOut,
  OverviewOut,
  PermissionStatus,
  RulePageOut,
  KeyboardConfigOut,
  KeyboardStatsOut,
  KeyboardSummaryOut,
  SettingsOut,
  StatusBarConfig,
  // v1.2.2（2026-10-21）：液态玻璃能力探测返回体
  FloatGlassSupport,
  TrendsOut,
  UpdateInfo,
  // v1.2.4（2026-10-22）：自动检查更新的返回体（静默，失败也返回 has_update:false）
  AutoUpdateInfo,
  Webview2Status,
  BackupConfig,
  // v1.3.0（P7-B）：窗口标题脱敏配置
  TitleMaskConfig,
  // v1.3.0（P7-C）：使用提醒配置
  ReminderConfig,
} from "../types";
import { mock } from "./mock";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}
export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) {
    return mock(cmd, args) as T;
  }
  // v0.7.10（2026-09-13）：首屏挂载期偶发 tauri「state not managed」瞬时竞态
  // （窗口 / 命令处理器就绪前的极短窗口）。该错误会瞬态自愈，重试即可恢复正常。
  // 仅对这类已知瞬态错误重试，不掩盖真实业务错误。
  const MAX = 6;
  let lastErr: unknown;
  for (let i = 0; i < MAX; i++) {
    try {
      return await invoke<T>(cmd, args);
    } catch (e) {
      lastErr = e;
      const msg =
        typeof e === "string"
          ? e
          : ((e as { message?: string })?.message ?? "");
      if (typeof msg === "string" && msg.includes("state not managed") && i < MAX - 1) {
        await new Promise((r) => setTimeout(r, 120 * (i + 1)));
        continue;
      }
      throw e;
    }
  }
  throw lastErr;
}

export const tracker = {
  start: () => call<boolean>("start_tracking"),
  current: () => call<CurrentForegroundOut>("get_current_foreground"),
  overview: (days: number, date: string, device?: string) =>
    call<OverviewOut>("get_overview", { days, date, device: device ?? null }),
  daily: (days: number, device?: string) =>
    call<DailySummaryOut[]>("get_daily_summaries", { days, device: device ?? null }),
  dailyCategories: (days: number, device?: string) =>
    call<DayCategoryOut[]>("get_daily_categories", { days, device: device ?? null }),
  hourly: (date: string, device?: string) =>
    call<HourlyBucketOut[]>("get_hourly_buckets", { date, device: device ?? null }),
  ranking: (days: number, date: string, device?: string) =>
    call<AppRankingOut[]>("get_app_ranking", { days, date, device: device ?? null }),
  categories: () => call<CategoryOut[]>("get_categories"),
  monthSummary: (year: number, month: number, device?: string) =>
    call<MonthSummaryOut>("get_month_summary", {
      year,
      month,
      device: device ?? null,
    }),
  checkPermissions: () => call<PermissionStatus>("check_permissions"),
  /**
   * 打开 macOS「隐私与安全性」面板。
   * v0.9.1：加 `pane` 参数 —— 截图要的是「屏幕录制」，此前只能跳「辅助功能」，
   * 用户落到错误页面里找不到本应用。缺省仍为辅助功能（保持既有调用点行为）。
   */
  openPrivacySettings: (pane?: "accessibility" | "screen_capture" | "input_monitoring") =>
    call<void>("open_privacy_settings", { pane: pane ?? null }),
  /**
   * 重启应用（退出并重新拉起进程）。
   *
   * 用途：macOS 的 TCC 授权只对**新启动**的进程生效 —— 用户在系统设置里打开「屏幕录制」
   * 开关后，当前进程仍然拿不到授权，必须重启应用。权限提示弹窗里的一键重启就调它。
   * ⚠️ 调用后进程会立刻退出，不要在其后写任何依赖返回值的代码。
   */
  restartApp: () => call<void>("restart_app"),
  /**
   * 重置本应用指定 TCC 服务的授权记录（仅 macOS）。
   *
   * 解「系统设置里开关开着、应用还说没权限」的死循环：授权记录一旦指向旧版本的
   * 代码签名指纹（未签名的包每次升级都会这样），系统设置界面清不掉，只能用
   * `tccutil reset <service>` 清。重置后必须重启进程（新授权只对新启动的进程生效），
   * 所以界面把「重置授权 + 重启应用」串成一个动作。
   *
   * v1.2.11：加 `pane` 参数。原来只清 `ScreenCapture`，而「辅助功能未授权」的提示
   * 也劝用户点同一个按钮 —— 清的是另一个服务，等于没修。现在两行各清各的：
   * `"screen_capture"` → `ScreenCapture`；`"accessibility"` → `Accessibility`。
   * v1.2.15：再加 `"input_monitoring"` → `ListenEvent`（界面上的「输入监控」与 TCC 服务名不同源）。
   * 缺省按屏幕录制（与后端 `reset_permission` 的缺省一致）。
   */
  resetPermission: (pane?: "accessibility" | "screen_capture" | "input_monitoring") =>
    call<string>("reset_permission", { pane: pane ?? null }),
  /**
   * @deprecated v1.2.11 起改用 {@link resetPermission}（可指定服务）。
   * 保留只为兼容旧调用点；等价于 `resetPermission("screen_capture")`。
   */
  resetScreenCapturePermission: () => call<string>("reset_screen_capture_permission"),
  checkWebview2: () => call<Webview2Status>("check_webview2"),
  openWebview2Download: () => call<void>("open_webview2_download"),
  checkUpdate: () => call<UpdateInfo>("check_for_update"),
  /**
   * 自动检查更新（v1.2.4）。启动后延迟调用，24h 节流，失败静默。
   * 永不 reject：所有失败都折叠成 `has_update: false`，调用方可直接 await 无需 try/catch。
   */
  autoCheckUpdate: () => call<AutoUpdateInfo>("auto_check_update"),
  /** 记录「用户不想装这个版本」，同版本不再提示；更高版本仍会提示。 */
  dismissUpdate: (version: string) => call<boolean>("dismiss_update", { version }),
  openUrl: (url: string) => call<void>("open_url", { url }),
  trends: (period: string, anchor: string, device?: string) =>
    call<TrendsOut>("get_trends", { period, anchor, device: device ?? null }),
  keyboardSummary: (days: number, date: string, device?: string) =>
    call<KeyboardSummaryOut>("get_keyboard_summary", { days, date, device: device ?? null }),
  keyboardStats: (period: string, anchor: string, device?: string) =>
    call<KeyboardStatsOut>("get_keyboard_stats", { period, anchor, device: device ?? null }),
  getKeyboardConfig: () => call<KeyboardConfigOut>("get_keyboard_config"),
  setKeyboardEnabled: (enabled: boolean) =>
    call<KeyboardConfigOut>("set_keyboard_enabled", { enabled }),
  clearKeyboardStats: () => call<void>("clear_keyboard_stats"),
  exportAll: (deviceId?: string) =>
    call<ExportResult>("export_all", { deviceId: deviceId ?? null }),
  /** v1.3.0（P7-D）：导出 CSV；scope = "sessions" 明细 | "daily" 日汇总。 */
  exportCsv: (scope: "sessions" | "daily", deviceId?: string) =>
    call<ExportResult>("export_csv", { scope, deviceId: deviceId ?? null }),
  backupAndPruneDevice: (deviceId: string) =>
    call<{ backup_path: string; deleted_count: number }>("backup_and_prune_device", {
      deviceId,
    }),
  importData: (content: string) => call<number>("import_data", { content }),
  getBackupConfig: () => call<BackupConfig>("get_backup_config"),
  saveBackupConfig: (s: { enabled: boolean; path: string; keepDays: number }) =>
    call<void>("save_backup_config", s),
  runBackupNow: () => call<ExportResult>("run_backup_now"),
  pruneData: (days: number, deviceIds?: string[]) =>
    call<number>("prune_data", {
      days,
      deviceIds: deviceIds && deviceIds.length > 0 ? deviceIds : null,
    }),
  revealPath: (path: string) => call<void>("reveal_path", { path }),
  devices: () => call<DeviceInfo[]>("get_devices"),
  devicesWithStats: () => call<DeviceStats[]>("list_devices_with_stats"),
  getSettings: () => call<SettingsOut>("get_settings"),
  saveSettings: (s: {
    idleThreshold: number;
    deviceName: string;
    dataRetentionDays: number;
  }) => call<boolean>("save_settings", s),
  rulesPage: (input: {
    keyword: string;
    page: number;
    pageSize: number;
    sortKey: string;
    sortDir: string;
  }) => call<RulePageOut>("get_rules_page", input),
  addRule: (r: {
    field: string;
    matchType: string;
    pattern: string;
    categoryId: string;
    priority: number;
    enabled: boolean;
  }) => call<number>("add_rule", r),
  updateRule: (r: {
    id: number;
    field: string;
    matchType: string;
    pattern: string;
    categoryId: string;
    priority: number;
    enabled: boolean;
  }) =>
    call<boolean>("update_rule", {
      rule: {
        id: r.id,
        field: r.field,
        match_type: r.matchType,
        pattern: r.pattern,
        category_id: r.categoryId,
        priority: r.priority,
        enabled: r.enabled,
      },
    }),
  deleteRule: (id: number) => call<boolean>("delete_rule", { id }),
  reclassify: () => call<number>("reclassify_all"),
  setAutostart: (enabled: boolean) => call<boolean>("set_autostart", { enabled }),
  getAutostartPref: () => call<boolean | null>("get_autostart_pref"),
  // ===== v0.7.5：状态栏系统指标（v0.7.6 起扩展网络字段，向后兼容）=====
  getSystemMetrics: () => call<MetricsOut>("get_system_metrics"),
  getDiskVolumes: () => call<DiskVolume[]>("get_disk_volumes"),
  // 网络详情仅在浮窗展开时读取；质量探测配置与状态栏配置分开持久化。
  getNetworkStatus: () => call<NetworkStatusOut>("get_network_status"),
  getNetworkProbeConfig: () => call<NetworkProbeConfig>("get_network_probe_config"),
  // 两个独立授权必须作为同一份权威快照提交，避免保存一项时覆盖另一项。
  // Rust 参数 public_ip_enabled 按 Tauri v2 规则在 JS 侧使用 camelCase。
  setNetworkProbeConfig: (enabled: boolean, publicIpEnabled: boolean) =>
    call<void>("set_network_probe_config", {
      enabled,
      publicIpEnabled,
    }),
  // ===== v0.7.6：状态栏配置（总开关 + 3 个子项）=====
  getStatusBarConfig: () => call<StatusBarConfig>("get_status_bar_config"),
  setStatusBarConfig: (config: StatusBarConfig) =>
    call<boolean>("set_status_bar_config", { config }),
  // ===== v1.2.2（2026-10-21）：悬浮窗液态玻璃能力探测 =====
  // 纯探测、无副作用；设置页打开时调一次，用来决定玻璃开关是否置灰并给出原因。
  // 不缓存：用户可能中途换系统 / 升级 macOS，每次进设置页重查成本可忽略。
  getFloatGlassSupport: () => call<FloatGlassSupport>("float_glass_support"),
  // ===== v1.3.0（P7-B）：窗口标题脱敏（仅对新保存 / 新导入数据生效，不改历史）=====
  getTitleMaskConfig: () => call<TitleMaskConfig>("title_mask_get_config"),
  setTitleMaskConfig: (config: TitleMaskConfig) =>
    call<void>("title_mask_set_config", { config }),
  // ===== v1.3.0（P7-C）：使用提醒通知 =====
  getReminderConfig: () => call<ReminderConfig>("reminder_get_config"),
  setReminderConfig: (config: ReminderConfig) =>
    call<void>("reminder_set_config", { config }),
  showReminderNotification: (title: string, body: string) =>
    call<void>("reminder_show_notification", { title, body }),
};
