/**
 * api/screenshot.ts
 * 截图相关的 IPC 封装（v0.8.0）。
 *
 * 设计思路：
 * - 与 tracker.ts 同约定：Tauri 内走 invoke，浏览器预览（无 __TAURI_INTERNALS__）返回安全默认值，
 *   使前端 UI 可脱离 Rust 单独预览。
 * - 只读命令（配置/列表/缩略图）在非 Tauri 环境返回空值；写命令（提交/删除）在非 Tauri 抛错，
 *   避免预览环境静默「假成功」。
 * - 参数命名遵循 Tauri v2 约定：Rust 侧 snake_case 形参，JS 侧传 camelCase（如 maxWidth / pngBase64）。
 * - **合成在前端**（v0.8.0 修订）：遮罩窗 canvas 把裁剪/标注/圆角画好后整体交给
 *   `screenshot_commit`，Rust 不再做像素加工 → 预览与导出逐像素一致。
 *
 * 修改历史：
 *   - 2026-10-17 @v1.1.1: 废弃 - 移除长图四件套（longStart / longCapture /
 *     longFinish / longCancel）与 `LongShotInfo`。遮罩窗是置顶窗，用户无法
 *     滚动它下方的目标页面，功能在现有遮罩窗架构内不可达。
 *   - 2026-12-28 @v1.3.0: 新增 - P7-A2 贴图钉住（口径①）：createPin / takePinReady / closePin
 *     三条 IPC 封装（不写历史、不落库、不写剪贴板）。
 */

import { invoke } from "@tauri-apps/api/core";
import { isTauri } from "./tracker";
import { mock } from "./mock";
import type {
  CaptureReadyPayload,
  OcrEngineInfo,
  OcrOut,
  PinPayload,
  ScreenshotConfig,
  ScreenshotOut,
  ScreenshotResult,
  ShortcutApplyResult,
} from "../types";

/** v0.9.4：屏幕录制授权状态快照（与 Rust `ScreenshotPermissionStatus` 字段一致，snake_case） */
export interface ScreenshotPermissionStatus {
  /** 官方预检 CGPreflightScreenCaptureAccess()（可能是过期 false，不能单独采信） */
  preflight: boolean;
  /** 窗口标题探针：readable / redacted / inconclusive */
  titles: string;
  /** 双信号取或后的最终判定：当前进程现在能不能抓屏 */
  permitted: boolean;
  /** 结构化原因码：ok / app_translocated / quarantined / adhoc_signature / not_granted */
  reason: string;
}

/** v0.8.0 默认配置（与 Rust `ScreenshotConfig::default()` 保持一致，仅用于预览兜底） */
export const DEFAULT_SCREENSHOT_CONFIG: ScreenshotConfig = {
  enabled: true,
  shortcut: "CmdOrCtrl+Shift+A",
  auto_save: false,
  corner_radius: 8,
  max_count: 200,
  // 仅预览兜底；真实默认由 Rust 按平台能力决定，进入应用后立即读取真值。
  ocr_engine: "system",
};

/** 提交参数：一张已经合成好的 PNG（含裁剪 / 标注 / 圆角） */
export interface CommitArgs {
  /** 本轮截图序号；Rust 用它拒绝旧会话与重复提交 */
  captureSeq: number;
  /** PNG data URL 或裸 base64（Rust 侧两种都容忍） */
  pngBase64: string;
  /** 写入系统剪贴板 */
  copy: boolean;
  /** 落盘到截图历史 */
  save: boolean;
}

export const screenshot = {
  getConfig: (): Promise<ScreenshotConfig> =>
    isTauri
      ? invoke<ScreenshotConfig>("screenshot_get_config")
      : Promise.resolve({ ...DEFAULT_SCREENSHOT_CONFIG }),

  /** 保存配置；返回值为快捷键的**真实注册结果**（applied=false 时 error 说明原因） */
  setConfig: (config: ScreenshotConfig): Promise<ShortcutApplyResult> =>
    invoke<ShortcutApplyResult>("screenshot_set_config", { config }),

  /** 手动触发一次截图（等价于按全局快捷键） */
  trigger: (): Promise<boolean> => invoke<boolean>("screenshot_trigger"),

  /**
   * v1.1.0：延时截图（借鉴 Snapzy）——倒计时 seconds 秒后进入正常截图流程。
   * 不抢焦点（可先摆好目标界面/菜单）；期间监听 screenshot-countdown 事件渲染倒计时，
   * 事件载荷为剩余秒数，收到 0 表示结束或取消。后端会把 seconds 钳制到 1..=30。
   */
  triggerDelayed: (seconds: number): Promise<boolean> =>
    invoke<boolean>("screenshot_trigger_delayed", { seconds }),

  /** v1.1.0：取消进行中的延时截图倒计时（无倒计时时为 no-op，返回 true 表示已置位） */
  cancelCountdown: (): Promise<boolean> => invoke<boolean>("screenshot_cancel_countdown"),

  /**
   * 取本次截图会话的整屏冻结帧（PNG data URL，物理像素原始分辨率）。
   * 只在遮罩窗内使用；会话结束（提交/取消）后返回空串。
   */
  frame: (): Promise<string> => invoke<string>("screenshot_frame"),

  /**
   * v1.2.11：主动拉取本次截图的元信息（消除 `capture-ready` 事件的竞态）。
   *
   * 遮罩窗是懒创建的，首次截图时 WebView 还在加载，Rust 侧的 `emit_to`
   * 会发给「尚未注册监听」的页面 → 事件丢失 → 首截只有半屏。
   * 前端在 `onMounted` 注册完监听后立刻调用本方法兜底。
   *
   * 返回 `null` 表示「已被事件消费」或「本轮尚无新截图」，调用方应忽略。
   */
  takeReady: (): Promise<CaptureReadyPayload | null> =>
    isTauri
      ? invoke<CaptureReadyPayload | null>("take_capture_ready")
      : Promise.resolve(null),

  commit: (args: CommitArgs): Promise<ScreenshotResult> =>
    isTauri
      ? invoke<ScreenshotResult>("screenshot_commit", { ...args })
      : Promise.resolve().then(() => mock("screenshot_commit", { ...args }) as ScreenshotResult),

  /** 取消指定序号的当前截图；旧会话迟到的取消由 Rust 安全忽略。 */
  cancel: (captureSeq: number): Promise<void> =>
    isTauri
      ? invoke<void>("screenshot_cancel", { captureSeq })
      : Promise.resolve().then(() => {
          mock("screenshot_cancel", { captureSeq });
        }),

  list: (limit = 60, offset = 0): Promise<ScreenshotOut[]> =>
    isTauri ? invoke<ScreenshotOut[]>("screenshot_list", { limit, offset }) : Promise.resolve([]),

  remove: (id: number): Promise<boolean> => invoke<boolean>("screenshot_delete", { id }),

  /** 批量删除（多选历史后一次性删除），返回实际删除的条数 */
  removeMany: (ids: number[]): Promise<number> =>
    isTauri ? invoke<number>("screenshot_delete_many", { ids }) : Promise.resolve(0),

  reveal: (id: number): Promise<void> => invoke<void>("screenshot_reveal", { id }),

  /** 缩略图 data URL（文件缺失时返回空串） */
  thumbnail: (id: number, maxWidth = 320): Promise<string> =>
    isTauri
      ? invoke<string>("screenshot_thumbnail", { id, maxWidth })
      : Promise.resolve(""),

  /**
   * 取字：对选区做本地离线 OCR。
   *
   * 矩形用**物理像素**（调用方自行按 `k` 换算）—— 与导出合成同一口径，
   * 免得 Rust 侧再猜一次 DPI。裁剪与识别都在 Rust 完成，不传图。
   */
  ocr: (x: number, y: number, width: number, height: number): Promise<OcrOut> =>
    invoke<OcrOut>("screenshot_ocr", { x, y, width, height }),

  /** 把取字结果写进系统剪贴板（走 Rust 的 arboard，避免依赖浏览器剪贴板权限） */
  copyText: (text: string): Promise<void> => invoke<void>("screenshot_copy_text", { text }),

  /**
   * 取字引擎信息（v0.9.0）：当前引擎 + 增强引擎资源是否齐备。
   * 非 Tauri 预览环境返回「都不可用」的安全值，避免预览里假装能用。
   */
  ocrEngineInfo: (): Promise<OcrEngineInfo> =>
    isTauri
      ? invoke<OcrEngineInfo>("ocr_engine_info")
      : Promise.resolve({
          kind: "system",
          system_available: false,
          system_engine: "",
          enhanced_ready: false,
          enhanced_models_ready: false,
          enhanced_runtime_ready: false,
          ort_lib: null,
          models_dir: null,
          enhanced_size_mb: 0,
        }),

  dir: (): Promise<string> =>
    isTauri ? invoke<string>("screenshot_dir") : Promise.resolve(""),

  // ===== v0.9.4：macOS 屏幕录制授权四件套 =====

  /**
   * 查询屏幕录制授权状态（紧凑授权弹窗 2s 轮询用）。
   * 非 macOS 平台恒返回 permitted=true（弹窗永不出现）。
   */
  permissionStatus: (): Promise<ScreenshotPermissionStatus> =>
    isTauri
      ? invoke<ScreenshotPermissionStatus>("screenshot_permission_status")
      : Promise.resolve({
          preflight: true,
          titles: "readable",
          permitted: true,
          reason: "ok",
        }),

  /** 主动请求屏幕录制授权（弹系统框；Rust 侧 spawn_blocking 包裹，IPC 可直接 await） */
  requestPermission: (): Promise<ScreenshotPermissionStatus> =>
    invoke<ScreenshotPermissionStatus>("screenshot_request_permission"),

  /** 打开「系统设置 → 隐私与安全性 → 屏幕录制」面板 */
  openPermissionSettings: (): Promise<void> =>
    invoke<void>("screenshot_open_permission_settings"),

  // ===== v1.3.0（P7-A2）：贴图钉住（口径① 钉住桌面）=====

  /**
   * 创建贴图窗口：传入合成好的 PNG（data URL）与选区在遮罩窗内的逻辑坐标 / 尺寸。
   * Rust 负责换算屏幕坐标（屏外回落主屏右上角）、建 `pin-*` 无边框置顶窗。
   * 贴图不写历史、不落库、不写剪贴板。
   */
  createPin: (
    pngBase64: string,
    x: number,
    y: number,
    width: number,
    height: number,
  ): Promise<string> =>
    isTauri
      ? invoke<string>("create_pin_window", { pngBase64, x, y, width, height })
      : Promise.resolve().then(
          () => mock("create_pin_window", { pngBase64, x, y, width, height }) as string,
        ),

  /** 一次性取走贴图载荷（贴图窗 onMounted 主动拉取，消除 pin-ready 事件竞态） */
  takePinReady: (pinId: string): Promise<PinPayload | null> =>
    isTauri ? invoke<PinPayload | null>("take_pin_ready", { pinId }) : Promise.resolve(null),

  /** 关闭指定贴图（仅接受 pin- 前缀 label；返回是否实际处理） */
  closePin: (pinId: string): Promise<boolean> =>
    isTauri ? invoke<boolean>("close_pin_window", { pinId }) : Promise.resolve(true),

  // ===== v1.3.4：滚动截长图（手动滚动 + 后台采样拼接 + 控制浮窗）=====

  /**
   * 进入长截图模式：遮罩窗整体鼠标穿透（滚轮直达页面），Rust 建控制浮窗并
   * 启动后台采样线程（150ms 自适应降频，行哈希对齐拼接）。
   * 选区传**物理像素**（相对冻结帧，前端按 payload.scale_factor 换算）。
   */
  beginLongshot: (
    captureSeq: number,
    x: number,
    y: number,
    width: number,
    height: number,
  ): Promise<void> =>
    invoke<void>("longshot_begin", { captureSeq, x, y, w: width, h: height }),

  /** 结束长截图（出图）：采样线程停采拼接，完成后向遮罩窗发 `longshot-done`。 */
  finishLongshot: (): Promise<void> => invoke<void>("longshot_finish"),

  /** 取消长截图（放弃拼接，回到截图编辑状态）：向遮罩窗发 `longshot-exited`。 */
  exitLongshot: (): Promise<void> => invoke<void>("longshot_exit"),

  /** 拉取长截图结果（base64 PNG，一次性：读后即删临时文件）。 */
  takeLongshotResult: (): Promise<string> => invoke<string>("longshot_take_result"),
};
