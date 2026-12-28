# ScreenTime Pro — 架构文档

<!--
备份记录：2026-12-25 修改前备份至 bak/v1.2.17-release-20261225/docs/ARCHITECTURE.md.bak（操作类型：同步 v1.2.17 架构基线，移除桌宠子系统）。
备份记录：2026-12-25 修改前备份至 bak/p7-v1.3.0-20261225/docs/ARCHITECTURE.md.bak（操作类型：P7-M1 CSV 导出，IPC 83→84）。
备份记录：2026-12-25 修改前备份至 bak/p7-v1.3.0-20261225/m2/docs/ARCHITECTURE.md.bak（操作类型：P7-M2 头部状态更新，纯前端 0 IPC）。
备份记录：2026-12-26 修改前备份至 bak/p7-v1.3.0-20261225/m3/docs/ARCHITECTURE.md.bak（操作类型：P7-M3 窗口标题脱敏，IPC 84→86，新增 title_mask 模块）。
备份记录：2026-12-28 修改前备份至 bak/p7-v1.3.0-20261225/m4/docs/ARCHITECTURE.md.bak（操作类型：P7-M4 使用提醒通知，IPC 86→89，新增 reminder 模块与 tauri-plugin-notification 依赖）。
备份记录：2026-12-28 修改前备份至 bak/p7-v1.3.0-20261225/m5/docs/ARCHITECTURE.md.bak（操作类型：P7-M5 贴图钉住，IPC 89→92，新增 screenshot/pin 子模块与 capabilities/pin.json）。
备份记录：2026-12-28 修改前备份至 bak/p7-v1.3.0-20261225/fix1/docs/ARCHITECTURE.md.bak（操作类型：审查修复 fix1——G1 贴图窗关闭销毁 / G2 通知改 notify-rust 直发 / G3 连续规则按规则独立 / G5 提醒口径 / G6 脱敏切片防 panic / G7 CSV 公式净化）。
文档说明（2026-12-01 @v1.2.15 精简）：
  - 本文是**架构基线**（模块地图 / IPC 契约 / 数据流 / 不变量），只反映**当前版本**的结构。
  - 逐版本改动过程不再在本文维护：看 `CHANGELOG.md`（本地留底）与 `git log`；对外 Release Notes 见
    https://github.com/Slk90s/screentime-pro/releases
  - 原逐版修改历史（v0.7.5 ~ v1.2.15）完整留底于 `bak/doc-slim-20261201/ARCHITECTURE.md`。
  - 改本文前先备份到 `bak/`（见 `bak/MANIFEST.md`）。
  - **IPC 命令数以 `generate_handler!` 实测为准，禁止照文档递推**（历史上多次对不上）。
  - 文档无 SemVer 版本号，版本声明跟随 `src-tauri/tauri.conf.json`。
-->

> 目的：给项目维护者与其他 Agent 提供"一张图看懂全貌"和"改哪里、不改哪里"指南。  
> 与 README 区别：README 是用户面（怎么装、怎么用），本文件是工程面（怎么搭、怎么扩）。  
> 最后更新：2026-12-28（**v1.3.0 已发版就绪（含未单独发布的 v1.2.17 桌宠下线），仅发布 GitHub、Gitee 停更**，当前工作区 IPC **92**，M1 +1 `export_csv`、M2 纯前端 0 IPC、M3 +2 `title_mask_*`、M4 +3 `reminder_*`、M5 +3 `pin_*`；**DDL 无变更**）。
> 本批新增（P7，见根目录 `P7-PLAN-2026-12-25.md`）：M1 CSV 导出 `export_csv(scope, device_id)`（`sessions` 明细 /
> `daily` 日汇总；UTF-8 BOM + RFC 4180 转义 + CRLF；写 `<app_data_dir>/exports/`，`db::csv_session_rows` / `csv_daily_rows`
> 联结 apps 按设备过滤）；M2 截图标注椭圆 + 序号（`src/screenshot/CaptureOverlay.vue` 的 `Op` / `Tool` / `paintOps` /
> 指针交互扩展，纯前端不改 IPC 与架构分层）；M3 窗口标题脱敏 `src-tauri/src/title_mask.rs`（规则校验 / 匹配 / 脱敏，
> 配置存 `settings.title_mask_config`；接入 `finalize_active_session` 落库、`get_current_foreground` 实时返回、
> `import_data` 导入落库三个出口；**不改写任何历史行**）；M4 使用提醒 `src-tauri/src/reminder.rs` +
> `tauri-plugin-notification` 已于 fix1 弃用（其桌面 `show()` 吞投递结果），改 `notify-rust = "=4.18.2"` 直发，
> 采样循环每拍判定、DB 汇总每 30 拍刷新（本地日期 + 当前设备），配置 / 运行态存 `settings.reminder_config` /
> `reminder_state`，触发后 `emit_to("main", "reminder-fired")` 由前端 i18n 组文案再发系统通知；M5 贴图钉住
> `src-tauri/src/screenshot/pin.rs`（口径①钉住桌面：动态 `pin-*` 无边框置顶窗，`PinState` 上限 8 张淘汰最旧，
> `create_pin_window` / `take_pin_ready` / `close_pin_window` 3 条 IPC，位置经 `window_bounds` 屏外回落主屏右上角，
> 不写历史 / 不落库 / 不写剪贴板；新 `capabilities/pin.json` 仅 `pin-*` 窗口生效）。
> 本轮验证：`cargo test --lib` **187 passed / 0 failed / 10 ignored**、Clippy `-D warnings` 零警告、`vue-tsc` 与 `vite build` 通过。
> 审查修复（fix1，2026-12-28，双验证员复核）：G1 贴图窗关闭改为真实销毁（`lib.rs` 关闭拦截仅限
> main / float / capture，`pin-*` 的 `Destroyed` 同步清 `PinState`；修复前贴图「关闭」只隐藏、
> webview 无限累积）；G2 系统通知弃用 `tauri-plugin-notification`（其 `show()` 吞投递结果导致
> 失败降级失效），改 **`notify-rust = "=4.18.2"` 直发**；G3 连续使用规则改按规则独立计时 / 触发 /
> 休息重置（原全局 `continuous_fired` 令多条连续规则互相屏蔽）；G5 提醒的 active 增量改
> 「扣尾部空闲 + 截断今日零点」口径（`commands.rs::active_effective_today_seconds`）；G6
> `title_mask` 的 `redact` 切片加 `is_char_boundary` 校验（大小写字节数变化的 Unicode 组合曾可 panic
> 中止采样循环）；G7 `csv_escape` 对 `= + - @` 公式前缀净化。
> 上一版 v1.2.17（待发布）覆盖：桌宠功能整体下线（IPC 99→83、窗口 5→3、备份 DTO 移除 `pet_state`）+ Windows 自启动 debug 守卫/路径自愈 + Gitee 镜像选版取最大 semver + macOS Tooltip 点击钉住后不关闭；详见 [`RELEASE.md`](RELEASE.md) §7 与 `CHANGELOG.md`。

---

## 1. 项目一句话

跨平台应用使用时长追踪（macOS / Windows / Linux），对标 iOS「屏幕使用时间」。**数据 100% 本地（SQLite bundled），零上传，隐私优先**。

栈：**Tauri 2 + Rust + Vue 3 + TypeScript + Vite + Chart.js 4 + vue-i18n 9**。当前开发版本 **v1.3.0（P7-M1~M5 已全部落地，待发版）**，上一版 **v1.2.17（待发布）**（详见 [`RELEASE.md`](RELEASE.md) 与 `P7-PLAN-2026-12-25.md`）。

> ⚠️ 本节版本号在 v0.7.0 → v0.7.5 期间**长期未更新**（曾停留在 v0.7.0），与 `tauri.conf.json` 脱节。
> 版本号唯一真实来源是 **`src-tauri/tauri.conf.json` 的 `version`**，改版本时务必回来同步本节。

---

## 2. 三层架构

```
┌─────────────────────────────────────────────────────────────────┐
│  Renderer (Tauri WebView, Vue 3 frontend)                       │
│  - 主窗口 Dashboard / Trends / Rules / Settings                 │
│  - 悬浮指标条独立 webview: FloatBar（CPU / 内存 / 网速 / 磁盘）   │
│  - 截图独立 webview: CaptureOverlay（冻结帧 + 选区 + 标注 + 工具栏）│
│  - API 抽象: src/api/*（tracker / config / db / screenshot 包装）│
└────────────────────┬────────────────────────────────────────────┘
                     │ Tauri IPC (snake_case 入参 → camelCase 参数 / 原样返回值)
┌────────────────────┴────────────────────────────────────────────┐
│  Core (Rust, src-tauri/src)                                     │
│  - commands.rs: 主 IPC 命令路由（56 条命令集中地）                │
│  - tracker/{macos,windows,linux}.rs: 平台采样器                 │
│  - categorizer.rs: 自动归类（Wikipedia + 本地字典 + LRU 缓存）   │
│  - db/: SQLite (rusqlite bundled, prepared statements)          │
│  - logging.rs + tauri-plugin-log: 统一日志                      │
└────────────────────┬────────────────────────────────────────────┘
                     │ 原生 API
┌────────────────────┴────────────────────────────────────────────┐
│  OS (macOS Accessibility API / Win32 / /proc)                    │
└─────────────────────────────────────────────────────────────────┘
```

**关键不变量**：所有跨进程数据流走 Tauri IPC。**Tauri v2 仅把命令**参数** camelCase ↔ snake_case，命令**返回值**原样序列化（Rust struct 字段名直接到前端）。**`types.ts` 注释里"自动转 camelCase"的旧说法是错的，已修正。

---

## 3. 模块地图（"改哪里"）

### 3.1 Rust 后端（src-tauri/src/）
| 模块 | 职责 | 改我会影响 |
|------|------|------------|
| `commands.rs` | 主 IPC 命令路由（56 个 `#[tauri::command]` 在本文件）；`lib.rs` 的 `generate_handler!` 合计注册 **92** 个 = 本文件 56 + `title_mask.rs` 2 + `reminder.rs` 3 + `screenshot/` 24（`mod.rs` 21 + `pin.rs` 3）+ `float_window.rs` 3 + `app_update.rs` 3 + `float_glass.rs` 1 | 前端 `api/*` 必须对齐字段名 |
| `lib.rs` (~700 行) | Tauri Builder、插件注册（含 `tauri-plugin-global-shortcut`）、`generate_handler!` 命令注册、系统托盘（含「截图」菜单项） | **新命令必须在此注册**，否则 invoke 报不存在 |
| `tracker/{macos,windows,linux}.rs` | 平台采样器（10s tick） | 跨平台数据一致性 |
| `tracker/mod.rs` | trait 抽象 + 后台循环 | — |
| `tracker/platform.rs` | `RawApp` 跨平台原始数据结构 | `classifier.rs` 入参 |
| `db/mod.rs` (~1236 行) | SQLite 连接池 + schema 管理 + 迁移队列 | 数据库迁移 |
| `db/models.rs` | 所有 DTO（前后端对接处，含 `ScreenshotOut`） | `src/types.ts` |
| **`classifier.rs`** (~181 行) | **分类规则引擎（纯逻辑，不依赖 DB）**：给定 `classification_rules` 规则 + 应用 → 分类 id。规则由上层内存缓存后传入 | 规则匹配语义。**`pattern` 与 `value` 两侧都必须小写化**，否则 `equals` 永不命中（v0.6.2-beta.17 踩坑） |
| `categorizer.rs` (~347 行) | 兜底自动归类：本地字典（60+ 软件）+ Wikipedia API + LRU 缓存 → `other`。**同步实现！** | 采样循环性能 |
| **`screenshot/`** | **v0.8.0 新增**：`ScreenshotState`（缓存帧 / 隐藏窗口记录 / 配置）+ `begin_capture`（隐自身→延时→`xcap` 抓主屏→显示 capture 窗）+ `screenshot_frame`（下发整屏 PNG 给遮罩窗）+ `screenshot_commit`（解码前端合成 PNG→剪贴板/保存→FIFO 清理→恢复窗口）+ `shortcut::apply`（`screenshot/mod.rs`）。**v0.8.1**：+`ocr.rs` 取字（Windows WinRT `Windows.Media.Ocr`，离线；`tidy_text()` 去中文单字间空格） | 截图主流程。**合成（裁剪/标注/圆角/阴影）已移交遮罩窗 canvas**，本模块只做编解码与落地；改这里不影响导出画质。**OCR 必须在 `spawn_blocking` 里跑**：COM 初始化与 WinRT 调用要求同线程 |
| **`window_bounds.rs`** | **v1.2.12 新增（整改 1.3）**：离屏几何 util（`monitor_rects` / `rect_visible` / `offscreen_target` / `clamp_to_visible_area` / `rect_from_logical`）。判「可见」要**两轴各 ≥1/3 重叠**；`offscreen_target` 是纯函数，便于单测。**v1.2.17**：桌宠下线后唯一调用方是悬浮指标条，删除 `FallbackCorner::BottomRight`，回落角固定右上角 | 悬浮指标条的位置恢复；改阈值会让 v1.2.1 那类 `(-695,159)` 陈旧坐标重新放行 |
| **`system_load/`** | **v0.7.5 新增**：`MetricsSampler` 统一指标采样器，产原始系统指标（CPU / 内存 / 磁盘 / 网速，1s 采样、磁盘 30s 缓存）。**三端统一**只由「悬浮指标条」展示（v0.7.11 起；原 macOS 菜单栏文字指标 `set_title` 已整体移除）。**v0.8.0**：`fullscreen.rs` 补 macOS 真全屏识别（`CGWindowListCopyWindowInfo` + `CGDisplayBounds`）。**v1.2.13**：网络采样按硬件接口优先、无硬件时虚拟兜底，并对每个接口独立差分；VPN/虚拟网卡不再与物理网卡重复累计，新接口历史计数也不会形成瞬时尖峰；`network_status` 另提供原生链路/介质/频段缓存与用户可选的 HTTPS p50/p95、jitter、失败率，IPC 不等待网络，探测失败不代表整台设备断网 | 悬浮条网络组展开详情；质量探测默认关闭，收起详情或隐藏浮窗后不再发起新请求 |
| `logging.rs` | 统一日志订阅器 | 日志路径 / 级别 |
| **`title_mask.rs`** | **v1.3.0（P7-B）新增**：窗口标题脱敏规则（`TitleMaskConfig` / `TitleMaskRule`）。`validate`（规则序号报错）、`mask_title`（5 种匹配方式，对齐 `classifier.rs`；`hide` 整段占位 / `redact` 命中片段 `***`；首条命中生效、幂等、非法 regex 不命中且 warn 一次）、`mask_bundle_sessions`（导入包）；配置存 `settings.title_mask_config`；本文件内含 2 条 IPC（`title_mask_get_config` / `title_mask_set_config`）。**只对新保存 / 实时 / 导入生效，不改写历史行** | 写库（`finalize_active_session`）、实时（`get_current_foreground`）、导入（`import_data`）三个出口都读 `AppState.title_mask`；改动匹配语义需同步单测与 `classifier.rs` 口径 |
| **`screenshot/pin.rs`** | **v1.3.0（P7-A2）新增**：贴图钉住（口径①钉住桌面）。`PinState`（`next_id` 序号 / `payloads` 一次性载荷 / `order` 上限 8 淘汰最旧）、`PinPayload`、`compute_pin_geometry`（遮罩窗物理原点 + 选区逻辑坐标 × `scale_factor` → `window_bounds::offscreen_target` 屏外回落主屏右上角 → 转回逻辑坐标）、3 条 IPC（`create_pin_window` / `take_pin_ready` / `close_pin_window`，只接受 `pin-` 前缀）；动态创建 `pin-{id}` 无边框置顶透明窗（不占任务栏、不可缩放、无阴影），建窗成功后才发 `pin-ready`（前端 take 兜底）；**不写历史 / 不落库 / 不写剪贴板** | 前端 `PinWindow.vue` / `CaptureOverlay.vue` 与 `capabilities/pin.json`（`windows: ["pin-*"]`）；上限 `MAX_PINS` 与几何回落口径；关闭仍复用 `screenshot_cancel` 收尾截图会话 |
| **`reminder.rs`** | **v1.3.0（P7-C）新增**：使用提醒通知。`ReminderConfig` / `ReminderRule`（三类规则 `daily_total_limit` / `app_daily_limit` / `continuous_limit`）、`validate`、`step`（纯逻辑判定：首触日一次、跨天清空、连续使用与空闲重置、运行态 `dirty` 按需落盘）、`ReminderRuntime`（存 `settings.reminder_state`；fix1 起连续使用状态按规则存 `HashMap<String, ContinuousState>`，多条连续规则互不屏蔽）、`dispatch_fired`（`emit_to("main", "reminder-fired")`，失败兜底中文系统通知）与 3 条 IPC（`reminder_get_config` / `reminder_set_config` / `reminder_show_notification`）。系统通知 **fix1 起走 `notify-rust = "=4.18.2"` 同步直发**（拿真实投递 `Result`；`tauri-plugin-notification` 的 `show()` 把投递结果吞掉已弃用；Windows AppUserModelID / macOS 应用标识差异在 `show_os_notification` 复刻） | 采样循环每拍调用 `tick_reminder`（`commands.rs`；active 增量用 `active_effective_today_seconds`——扣尾部空闲 + 截断今日零点）；前端主窗监听 `reminder-fired` 组 i18n 文案并回调通知命令；运行态仅在触发 / 跨天 / 重置时写盘 |

> **`classifier.rs` 与 `categorizer.rs` 是两个不同东西**，勿混淆：
> `classifier` 按**用户定义的规则**匹配（纯计算、可单测）；`categorizer` 是规则都没命中时的**兜底**
> （本地字典 → 联网 Wikipedia → `other`），且**必须保持同步实现**（v0.4.1 死锁教训，见 §9）。

### 3.2 前端结构（src/）
| 目录 | 职责 |
|------|------|
| `src/api/` | Tauri invoke 的薄封装（tracker / config / db / screenshot） |
| `src/views/` | 主窗口 4 个页面（Dashboard/Trends/Rules/Settings） |
| `src/components/` | 共用组件（Chart 系、AppIcon、DailyBarChart 等） |
| `src/float/` | **悬浮指标条**（独立 `float` webview，`FloatBar.vue`） |
| `src/screenshot/` | **截图子系统**（独立 `capture` webview，`CaptureOverlay.vue`） |
| `src/lib/` | 通用工具（logger、format 等） |
| `src/types.ts` | **前后端对接**类型（snake_case 镜像 Rust struct） |

> ⚠️ **桌宠子系统已整体下线（v1.2.17）**：`src/pet/`、`src-tauri/src/pet/`、`pet` / `pet-menu` 两窗口、
> `capabilities/pet*.json`、16 条桌宠 IPC 与 `pet_state` 持久化均已删除（用户反馈不实用）。
> 当前 Tauri 窗口只有 3 个：`main`（主窗口）、`float`（悬浮指标条）、`capture`（截图遮罩）。
> 历史结构见 `bak/v1.2.17-release-20261225/docs/ARCHITECTURE.md.bak`。

---

## 4. 数据流示例

### 4.1 主窗口实时指示（已修的 HIGH bug）
```
Rust: get_current_foreground() → CurrentForegroundOut {
  name: String, process_name, window_title?, category_id,
  idle_seconds: u64, session_seconds: u64, tracking: bool
}
（snake_case 原样序列化）

↓ invoke

src/api/tracker.ts:        tracker.current() = invoke('get_current_foreground')

↓ ref

src/App.vue:               live.value.process_name / window_title / session_seconds
                           （注意是 snake_case，不是 camelCase）
```

### 4.2 悬浮指标条原生拖拽收尾
```
FloatBar.vue 拖拽（原生 startDragging）
    ↓ 松手后
waitPrimaryRelease() → invoke('primary_button_down')（40ms 轮询全局左键是否仍按下）
    ↓ 已松开
读 outerPosition() / scaleFactor() → persistPosition() 写入本地位置记忆
```
> `primary_button_down` 原属 `pet/hit_mask.rs`（桌宠下线后 v1.2.17 迁入 `float_window.rs`）；
> 位置恢复走 `window_bounds.rs`（离屏回落右上角 + 24px 边距）。

---

## 5. IPC 契约（当前工作区 92 个命令；v1.2.16 发布版 99 个）

Rust 端在 `commands.rs` / `title_mask.rs` / `reminder.rs` / `screenshot/` / `float_window.rs` / `app_update.rs` / `float_glass.rs` 定义，**在 `lib.rs` 的 `generate_handler!` 注册**；前端通过 `src/api/*` 调用。**改 IPC 必须同时改两端，并记得注册。**

> 实测对账（v1.3.0 · M5）：`generate_handler!` **92** = `commands.rs` 56 + `title_mask.rs` 2 + `reminder.rs` 3 +
> `screenshot/mod.rs` 21 + `screenshot/pin.rs` 3 + `float_window.rs` 3 + `app_update.rs` 3 + `float_glass.rs` 1
> （逐文件 `#[tauri::command]` 函数数同为 92，不含注释中的字样）。`export_csv` 为 v1.3.0（P7-M1）+1；
> `title_mask_get_config` / `title_mask_set_config` 为 v1.3.0（P7-M3）+2，无历史重写命令；
> `reminder_get_config` / `reminder_set_config` / `reminder_show_notification` 为 v1.3.0（P7-M4）+3；
> `create_pin_window` / `take_pin_ready` / `close_pin_window` 为 v1.3.0（P7-M5）+3；
> `AppRankingOut` 追加 `process_name` 字段（M4，变更既有命令返回体、不新增命令）；
> v1.2.17 桌宠下线净减 16 条（原 17 条中保留 `primary_button_down` 并迁入 `float_window.rs`）。

| 类别 | 命令 | 说明 |
|------|------|------|
| 追踪 | `start_tracking` | 启动采样循环（启动后由应用生命周期托管） |
| 实时 | `get_current_foreground` | 当前前台应用（v0.5→v0.6.1 字段名 bug 已修） |
| 数据 | `get_overview` / `get_daily_summaries` / `get_daily_categories` / `get_month_summary` / `get_hourly_buckets` / `get_app_ranking` | Dashboard / Trends 用 |
| 趋势 | `get_trends` | 周 / 月同比 |
| 规则 | `get_rules_page` / `add_rule` / `update_rule` / `delete_rule` / `reclassify_all` | 归类规则搜索分页 + CRUD + 一键重算历史 |
| 分类 | `get_categories` | 分类字典 |
| 设置 | `get_settings` / `save_settings` | 通用配置与空闲阈值（阈值在 SettingsOut 内，无独立 IPC） |
| 自启 | `set_autostart` / `get_autostart_pref` | 开机自启 |
| 数据管理 | `export_all` / `export_csv`（**v1.3.0**）/ `import_data` / `prune_data` / `backup_and_prune_device` / `get_backup_config` / `save_backup_config` / `run_backup_now` | 导出导入、清理、本地自动备份。`export_csv(scope, device_id)`：`scope` 仅 `sessions`（会话明细）/ `daily`（按本地日期+应用+设备聚合），UTF-8 BOM + RFC 4180 转义 + CRLF，写 `<app_data_dir>/exports/screentime_{scope}{_设备后缀}_{YYYY-MM-DD}.csv`；只导出不导入，JSON 备份格式不变 |
| 标题脱敏（`title_mask::`，**v1.3.0**） | `title_mask_get_config` / `title_mask_set_config` | 窗口标题脱敏规则（共 2 个）。配置存 `settings.title_mask_config`（缺省关闭，无 DDL）；保存前 `validate`；只作用于新落库会话、`get_current_foreground` 实时返回与导入数据，**不提供历史重写 / 回填命令** |
| 使用提醒（`reminder::`，**v1.3.0**） | `reminder_get_config` / `reminder_set_config` / `reminder_show_notification` | 使用提醒通知（共 3 个）。配置存 `settings.reminder_config`、运行态存 `reminder_state`（无 DDL；连续使用状态按规则存 `continuous` Map）；`reminder_set_config` 先 `validate` 再落库并重置运行态；`reminder_show_notification` 由前端 i18n 文案传入后经 `notify-rust` 直发系统通知，失败返回 Err 由前端降级应用内提示 |
| 多设备 | `get_devices` / `list_devices_with_stats` | 多设备合并 |
| 截图（`screenshot::`） | `screenshot_get_config` / `screenshot_set_config` / `screenshot_trigger` / `screenshot_trigger_delayed` / `screenshot_cancel_countdown` / `screenshot_frame` / `take_capture_ready` / `screenshot_commit` / `screenshot_cancel` / `screenshot_list` / `screenshot_delete` / `screenshot_delete_many` / `screenshot_reveal` / `screenshot_thumbnail` / `screenshot_dir` / `screenshot_ocr` / `screenshot_copy_text` / `ocr_engine_info` / `screenshot_permission_status` / `screenshot_request_permission` / `screenshot_open_permission_settings` | 配置、触发/延时、冻结帧、提交/取消、历史、OCR、引擎信息与 macOS 权限，共 **21** 个。`screenshot_commit` 必须携带 `captureSeq` 并通过活动帧校验与 single-flight 锁，过期/重复提交不得产生副作用。 |
| 贴图钉住（`screenshot::pin::`，**v1.3.0**） | `create_pin_window` / `take_pin_ready` / `close_pin_window` | 贴图钉住（口径①，共 3 个）。`create_pin_window(pngBase64, x, y, width, height) -> label` 动态建 `pin-*` 无边框置顶透明窗（上限 8 张，超出关最旧并释放载荷；屏外回落主屏右上角）；`take_pin_ready(pinId)` 一次性取走载荷；`close_pin_window(pinId)` 仅接受 `pin-` 前缀。贴图不写截图历史、不落库、不进备份/导出；建窗成功发 `pin-ready` 事件，前端 take 兜底；钉住后由前端调既有 `screenshot_cancel` 收尾会话 |
| 系统指标 | `get_system_metrics` / `get_disk_volumes` / `get_network_status` / `get_network_probe_config` / `set_network_probe_config` / `get_status_bar_config` / `set_status_bar_config` | CPU/内存/磁盘/网速与网络详情；磁盘查询不推进网络差分基准，质量探测默认关闭且后台单飞（共 7 个） |
| 键盘输入（**v1.2.14**） | `get_keyboard_summary` / `get_keyboard_stats` / `get_keyboard_config` / `set_keyboard_enabled` / `clear_keyboard_stats` | 物理按键次数（USB HID usage id 作跨平台键位标识）按 `设备 + 自然日 + 键位` 聚合，**不落文字、顺序、时间戳与应用归属**。默认关闭；查询前先 flush 内存待写桶，所以概览卡与热力图在新按键后 ≤1s 见数（共 5 个）。**v1.2.15**：`get_keyboard_stats` 的 `period` 支持 `day`（选定某天的热力与 Top 键位），并回显 `period` + `last_key_id` / `last_key_seq`（进程内最近按下的键位与自增序号，只用于热力图闪烁，重启即清零）。 |
| 悬浮指标条（`float_window::`） | `move_float_window` / `resize_float_window` / `primary_button_down` | 位置、尺寸与全局左键是否仍按下（共 3 个；显隐由 Rust 统一控制，无 show/hide IPC）。`primary_button_down` 供悬浮条原生拖拽后等待真正松手再落位置（v1.2.17 自 `pet/hit_mask.rs` 迁入） |
| 权限 | `check_permissions` / `open_privacy_settings` / `restart_app` / `reset_permission` / `reset_screen_capture_permission` | macOS 辅助功能、屏幕录制、重启与按服务重置（共 5 个）。`check_permissions` 返回 `{ accessibility, screen_capture }`，屏幕录制沿用双信号口径。 |
| 环境 | `check_webview2` / `open_webview2_download` / `reveal_path` | Windows WebView2 检测等 |
| 元 | `check_for_update` / `auto_check_update` / `dismiss_update` / `open_url` / `export_logs` / `get_log_size` / `get_log_dir` | 版本告知、自动检查/忽略与日志导出（共 7 个） |
| 应用内升级（`app_update::`，**v1.2.11**） | `app_update_supported` / `check_app_update` / `install_app_update` | Tauri 官方 updater（ed25519 验签）。**与上面的 `check_for_update` 是两套并存的东西，别混用**：`check_for_update` 只「告知」有新版本并跳浏览器（macOS / deb / rpm 只能走这条）；`app_update::*` 才真正下载并安装（仅 Windows nsis / Linux AppImage）。<br>平台门控在 `install_supported()`：`bundle_type()` 是打包时 patch 进二进制的静态变量，**开发态为 `None`**，所以 `cargo run` 下判为不支持 —— 这是保守且正确的行为，不是 bug。<br>⚠️ **Windows 装完进程立即退出**（upstream `install_inner` 在 `ShellExecuteW` 后直接 `process::exit(0)`），`install_app_update` 的 Promise 永不 resolve，前端不得写「安装成功」提示；Linux 则由 Rust 侧装完调 `app.restart()`。 |

完整列表（权威）：`src-tauri/src/lib.rs` 的 `.invoke_handler(tauri::generate_handler![...])`。

> ⚠️ **本节曾长期与实际代码不符**，以下旧写法会直接报「命令不存在」，勿再沿用：
> `list_rules` → 实际 `get_rules`；`get_today_summary` → 实际 `get_overview`；
> `get_app_summaries` → 实际 `get_app_ranking`；
> `get_log_path` → 实际 `get_log_dir`。
> （`set_pet_passthrough` 等桌宠命令已于 v1.2.17 随桌宠下线删除，不再存在。）

---

## 6. SQLite 表结构（sql/schema.sql 为唯一权威）

数据库由 `rusqlite` bundled 在首次启动时按 `sql/schema.sql` 自动建表；`seed_categories.sql` / `seed_rules.sql` 注入初始分类与归类规则。**以 `sql/schema.sql` 为准**，下表为当前结构：

| 表 | 关键列 | 用途 |
|----|--------|------|
| `apps` | id, name, process_name(UNIQUE+platform), exe_path, icon_blob, category_id, platform | 应用主表（每进程每平台一行） |
| `sessions` | id, app_id(FK), start_at, end_at, duration_seconds, date, window_title, device | 主采样表（append-only，每次使用一段） |
| `key_usage_daily` | device+date+key_id(联合 PK), count, updated_at | 键盘按日聚合（v1.2.14 新增；updated_at 供导入合并取较新快照） |
| `categories` | id(TEXT PK), name, color | 归类字典（social/productivity/...） |
| `classification_rules` | id, field(process_name/window_title/exe_path/bundle_id/name), match_type(contains/equals/prefix/suffix/regex), pattern, category_id, priority, enabled | 自动归类规则（约 40 条种子） |
| `settings` | key(TEXT PK), value | 简单键值配置（autostart、截图配置、设备名 `device_name:{id}`、更新节流戳等；旧库里可能残留 `pet_state` 行，v1.2.17 起不再读写，无害） |
| **`screenshots`** | id, file_name, width, height, bytes, created_at, device | **v0.8.0 新增**：截图历史元数据（文件实体在 `<app_data_dir>/screenshots/`，FIFO 超限移入系统回收站；索引 `idx_screenshots_created`） |

**注意**：**v1.2.17 无 DDL 变更**（桌宠下线只删代码与 IPC；旧备份中的 `pet_state` 字段由 serde 忽略，导入不受影响）。~~daily_summaries 日聚合缓存表~~ 为死表（v1.2.5 停写），**v1.2.16 迁移 v1 已 DROP**。**schema 变更机制（v1.2.16 起）**：`sql/schema.sql` 只承载幂等基线（只加不删）；破坏性/一次性变更在 `db/mod.rs::migrate()` 追加 `if version < N` 块并盖 `PRAGMA user_version`，每个迁移恰好执行一次。

---

## 7. （已移除）桌宠皮肤系统

**v1.2.17 随桌宠功能整体下线移除**：`PetSkinManifest` 契约、`PetSkinRenderer` 渲染协议、
跨 webview 事件同步（`pet-skin-changed` / `pet-custom-updated` / `pet-store-updated`）与
`pet/drag.rs` 拖拽循环均已不在当前代码中。历史内容见 `bak/v1.2.17-release-20261225/docs/ARCHITECTURE.md.bak`。

---

## 8. 扩展指南

> 原 §8.1「新增一个宠物皮肤」与 §8.2「新增类似桌宠的小部件」随 v1.2.17 桌宠下线移除。
> 新增独立辅助窗口可参考现有 `float` / `capture` 窗口（`tauri.conf.json` 窗口定义 + `capabilities/*.json` + `App.vue` 分支）。

### 8.3 跨进程持久化新表
1. `sql/<feature>.sql` 写迁移
2. `db/mod.rs::migrate()` 注册该文件
3. `db/models.rs` 加对应 DTO
4. `commands.rs` 加 `#[tauri::command]` 暴露
5. `src/types.ts` 镜像同名 DTO（snake_case）
6. `src/api/<feature>.ts` 加 wrapper

---

## 9. 关键不变量（踩坑沉淀）

| 不变量 | 为什么 |
|--------|--------|
| 采样循环**绝不**嵌套 `block_on` 同步函数 | v0.4.0 → v0.4.1 死锁；改 `spawn_blocking` / `reqwest::blocking` |
| 命令**返回值** snake_case，命令**参数** camelCase | Tauri v2 行为：仅参数转换；`types.ts:66` 旧注释是错的 |
| `classifier` 比较时 `value` 与 `pattern` **两侧都小写化** | 只小写一侧则 `equals` 永不命中 → "规则没生效"（v0.6.2-beta.17） |
| 所有 `Mutex::lock()` → `unwrap_or_else(|e| e.into_inner())` | poison 雪崩 |
| macOS 权限用 `AXIsProcessTrustedWithOptions({prompt:false})` | ad-hoc 签名下 `AXIsProcessTrusted` 因 identifier 漂移永远返回 false |
| 日志走 `logging.rs` + tauri-plugin-log | 散打日志抓不到；前后端同文件 |
| 文件头部必带修改历史 (`- YYYY-MM-DD @vX.Y.Z: 类型 - 说明`) | 防 agent 幻视（CONVENTIONS §1.1, §2） |

---

## 10. 约定（详见 [`CONVENTIONS-screentime-pro.md`](../CONVENTIONS-screentime-pro.md)）

- **命名分层**：DB 列 `snake_case` / Rust 字段与函数 `snake_case` / IPC 参数 camelCase↔snake_case 自动转 / **IPC 返回值原样 snake_case** / 前端内部 `camelCase`；类型 PascalCase / 常量 UPPER_SNAKE
- **注释**：所有源码强制中文（公开 API、关键设计、复杂算法、行内、注释、TODO/FIXME）
- **文件头**：必带修改历史（`YYYY-MM-DD @vX.Y.Z: 类型 - 说明`）
- **版本同步点**：`src-tauri/tauri.conf.json` 的 `version` 为唯一真实来源；UI 硬编码版本号用 `app.getVersion()`。**`Cargo.toml` 的 version 不参与发布，勿顺手对齐**
- **发布红线**：构建成功 ≠ 可发布；**必须等用户明确「发布」** 才能 push/tag/release。流程见 [`RELEASE.md`](RELEASE.md)

> 本条在 v0.7.5 之前写的是「详见 CONVENTIONS.md」，但该文件从未存在（死链）。
> 项目专属约束已于 2026-09-04 建立，路径为仓库根 **`CONVENTIONS-screentime-pro.md`**；
> 与 `AGENTS.md` / `CHANGELOG.md` 同属约束类文档，已由 `.gitignore` 排除，不传 GitHub。

---

## 11. 文件清单速查

```
根目录（约束类文档，已 gitignore，不传 GitHub）
├── CONVENTIONS-screentime-pro.md ← 项目专属代码约束（本空间首要约束，见 §10）
├── CHANGELOG.md                  ← 本地详细变更留底
└── AGENTS.md                     ← （建议补）项目级 Agent 启动规则

src-tauri/
├── Cargo.toml           ← Rust 依赖（version 为 0.1.0，**不参与发布**，勿对齐）
├── tauri.conf.json      ← VERSION IS HERE（唯一真实来源，决定 CI tag 与产物名）
└── src/
    ├── main.rs          ← App 入口（仅转调 lib）
    ├── lib.rs           ← Tauri Builder / 插件（含 global-shortcut）/ generate_handler! 命令注册 / 托盘
    ├── commands.rs      ← 主 IPC 命令路由（56 个）+ title_mask（2）+ reminder（3）+ screenshot/（21）+ screenshot/pin（3）+ float_window（3）+ app_update（3）+ float_glass（1）= 92
    ├── screenshot/      ← v0.8.0 截图 Rust 端（mod：捕获 / 下发整屏帧 / 解码落库 / 快捷键；合成在前端 canvas）；
    │                       v1.3.0（P7-A2）新增 pin.rs（贴图钉住 pin-* 动态窗 / PinState / 3 条 IPC）
    ├── tracker/         ← 平台采样（mod / platform / macos / windows / linux）
    ├── db/              ← SQLite（mod 1236 行 / models）
    ├── classifier.rs    ← 分类规则引擎（纯逻辑，不依赖 DB）
    ├── categorizer.rs   ← 兜底归类：字典 + Wikipedia + LRU（必须同步实现）
    ├── system_load/     ← 系统指标采样（mod / macos / linux / windows / metrics / network / fullscreen），三端统一由悬浮指标条展示
    ├── logging.rs
    ├── window_bounds.rs  ← v1.2.12 离屏几何 util（v1.2.17 起唯一调用方为 float_window；可见性判定 + 右上角回落）
    └── error.rs

src-tauri/capabilities/
├── default.json         ← 主窗口（main）权限集
├── float.json           ← 悬浮指标条（保留原生 `allow-start-dragging`）；含日志权限
├── capture.json         ← v0.8.0 截图窗口（capture）权限集；含日志权限
└── pin.json             ← v1.3.0（P7-A2）贴图钉住窗口（pin-*）权限集：event listen + start-dragging + close，不放宽主窗口能力

src/
├── App.vue              ← 主窗口 / 贴图钉住（pin-*）/ 悬浮条 / 截图 分支根
├── types.ts             ← DTO 镜像（snake_case，Rust struct 原样）
├── api/                 ← invoke 包装 + mock（无 Tauri 环境调试用；含 screenshot.ts）
├── views/               ← 主窗口 4 页（Settings 最重）
├── components/          ← 通用组件 + 图表
├── float/               ← 悬浮指标条（FloatBar.vue，独立 float webview）
├── screenshot/          ← v0.8.0 截图子系统（CaptureOverlay.vue）；v1.3.0 新增 PinWindow.vue（贴图钉住窗）
├── i18n/                ← vue-i18n 词条（zh-CN / en-US，必须双语同步）
├── utils/               ← 格式化 + HID 键位命名（keyLabel.ts，热力图 / Top 榜 / 柱图共用）
└── lib/                 ← logger

docs/                    ← ⚠️ .gitignore 默认排除 docs/*.md，仅以下两份白名单入库
├── ARCHITECTURE.md      ← 本文件（工程面）  [入库]
└── RELEASE.md           ← 版本管理与发布流程（唯一权威）  [入库]

# 以下为本地工作目录（已 gitignore，不入库，仅本机参考）：
#   release/v0.x.y/      历史版本归档与 Release Notes（本地草稿）
#   output/              本地构建产物 / 安装包
# 计划/规格类文档（pet-assets-manifest / I18N_PLAN / v060-pet-plan 等）已移出仓库，仅本地保留。

sql/                     ← SQLite 迁移（已恢复入库，为数据库唯一权威）
.github/workflows/build.yml ← 三平台 CI，push v* tag 触发
```

> **往 `docs/` 新增需公开的文档时，必须同步在 `.gitignore` 加白名单例外**
> （当前仅 `!docs/ARCHITECTURE.md`、`!docs/RELEASE.md`），否则会被 git 静默忽略——
> `RELEASE.md` 此前"被引用却不存在"正是这个原因。

---

## 12. 本地自测入口（均在本地工作目录，已 gitignore，不入库）

| 路径 | 用途 |
|------|------|
| `output/` | 本地构建产物、安装包、临时调试文件 |
| `release/v0.X.Y/` | 本地 dmg / AppImage / deb 自测包与 Release Notes 草稿 |
| 各版本 `NOTES.md` | 发布说明草稿（**需人工**回填到 `build.yml` 的 `releaseBody`，见下） |

> ⚠️ `build.yml` 的 `releaseBody` 是**硬编码死文本**，不会自动跟随版本。
> 当前仓库三份（windows / linux / macos job）**仍为 v1.2.16 的文案**（逐字节相同，各 1612 字节 / 16 行）。
> **v1.2.17 发版前必须先替换为本版文案**（按 [`RELEASE.md`](RELEASE.md) §3.1 / §5，由维护者确认后注入），
> 否则线上 Release Notes 会显示上一版内容。

---

**遇到不确定**：先读本文件 §3 模块地图 + §8 扩展指南，再动手改。改完务必补 §10 注释与修改历史。
