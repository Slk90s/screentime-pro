# ScreenTime Pro — 架构文档

<!--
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
> 最后更新：2026-12-05（同步至 **v1.2.16**，当前工作区 IPC **99**，本轮无新增命令；**DDL 有变更**：迁移 v1 DROP 死表 `daily_summaries` 与冗余索引 `idx_apps_proc`，老库启动自动升级）。
> 本版覆盖：macOS「输入监控」权限链路（探针 tap 把应用登记进系统列表 + `Privacy_ListenEvent` 跳转 +
> `input_monitoring` 权限位 + 缺权限不再假写开关）、键盘统计 `period="day"` 按天选期与进程内实时键位闪烁、
> 趋势柱图按需重绘（签名与数值双比对）、设置页截图卡长文案迁入 Tooltip、`src/utils/keyLabel.ts` 统一 HID 键位命名。
> 上一版 v1.2.14 覆盖：三端物理键盘计数（`key_usage_daily`，默认关闭）与趋势页键盘热力子页、趋势按周/月选期、
> 分类规则迁入设置并改服务端搜索分页、Windows 液态玻璃配色去灰、设置长文案收进 Tooltip。
> 本轮验证：`cargo test --lib` **145 passed / 0 failed / 10 ignored**、Clippy `-D warnings` 零警告、
> `vue-tsc` 与 `vite build` 通过；macOS 侧编译只能由 CI 验（本机交叉编译缺 `cc`）。
> ⚠️ 真人连续打字的闪烁节奏、macOS 输入监控弹框与「输入监控」列表登记、小键盘纠正后的实际点位、
> Linux X11 运行时仍未实体机验收，不在本文中提前宣称通过。
> ① **桌宠原生拖拽从未生效（整改 1.1，一行修复）**：`capabilities/pet.json` 缺
> `core:window:allow-start-dragging` → 前端 `startDragging()` 每次被 ACL 拒 → catch → 回退到
> 「每帧 `invoke('move_pet_window')` 搬窗」。v0.6.2-beta.28 那句「已根治」修的是**回退路径**的竞态，
> 而入口一直是死的。对照证据：`float.json` 早已有同一权限、悬浮条原生拖拽一直可用；而
> `gen/schemas/acl-manifests.json` 里 `core:window:default` 全 28 项**不含**它。
> ② **macOS 走 Rust 侧拖拽循环（整改批次 2，新模块 `pet/drag.rs`）**：双轨 —— Win/Linux 用原生
> （① 之后才真正生效），macOS 与「原生抛错」兜底走 8ms 循环读**全局光标**自己搬窗。
> 不上 mac 原生的理由（读 tao 0.35.3）：mac 的 `start_dragging` 是**合成一个假 `LeftMouseDown`**
> （`NSEventSubtype::WindowExposed`、pressure 硬编码 1.0）再调 `performWindowDragWithEvent:`，
> 对无边框透明窗不稳定，且**异步返回** → Promise 在拖拽刚开始就 resolve，前端立刻读位置收尾，
> 状态必然错乱。这套形态顺带解决旧手动路径的结构性缺陷：**没有 `setPointerCapture`、监听挂在
> `window` 上**，光标一甩出宠物矩形就收不到 pointermove → 桌宠掉队、松手回跳。
> ③ **线程约束（源码核实，非推测）**：tauri-runtime-wry 2.11.4 的 `send_user_message`
> （lib.rs:235-255）在主线程**内联执行**、否则 `proxy.send_event` **fire-and-forget**，
> `WindowMessage::SetPosition` 最终在主线程落地 ⇒ 循环里调 `set_position` 安全，
> **不需要** `run_on_main_thread`；而 `getter!` / `window_getter!`（:197-211）一律
> 「发事件 + `rx.recv()` 阻塞等回」⇒ **循环内零窗口 getter**，`end_drag` 回传的是循环自己记的
> 最后一个目标值，不是 `outer_position()` 的查询结果（`set_position` 异步投递，刚投的几帧还没落到
> NSWindow，去问会拿到历史值，写进持久化就是「拖完回跳」）。
> ④ **离屏校验抽成公共 util（整改 1.3）**：新增 `window_bounds.rs`，float 与 pet 共用同一判据
> ——**两轴各 ≥1/3 重叠**才算可见（旧 float 实现只有 `overlap_x`，竖着甩出屏外一路放行）。
> `move_pet_window` 新增 `clamp` 参数且**默认 false**：拖拽每帧调用时纠偏会让窗口在用户手里弹跳，
> 只有恢复 / 开关切换才传 true。
> ⑤ **启动恢复桌宠（整改 1.2，⚠️ 与整改方案的字面写法有偏差）**：方案原写「`lib.rs` setup 读
> 持久化 enabled」，实际做不到——桌宠开关只存在 localStorage `screentime-pet`（`PetWindow.vue`
> 深看 + `persistSuspended`），Rust 侧读不到，故改为**前端驱动**：pet webview 的 `onMounted` 末尾
> `restorePetOnStartup()`（enabled → setSize → `move_pet_window{clamp:true}` → show）。
> 修前的现状是 `enabled:true` 但重启后窗口不出现、设置页开关还显示「开」。
> ⑥ **Linux X 连接缓存（整改 1.4）**：`cursor_logical` 的 linux 分支旧写法每次
> `x11rb::connect(None)` 新建 socket（被穿透轮询以 ~18Hz 调用，拖拽循环再加一条 125Hz 线程），
> 改为 `thread_local!` + `Arc<RustConnection>`，读失败即弃缓存、下轮重连自愈。
> ⚠️ 探针实锤一个坑：`RustConnection`（x11rb 0.13.2，`rust_connection/mod.rs:65` 是 socket +
> 若干 Mutex）**没有实现 `Clone`**，首版 `conn.clone()` 在 Linux 上直接 E0599 编不过。这段
> cfg 门控代码在 Windows 本机 `cargo check` **根本不编译**，整包交叉 check 又被 libdbus-sys 的
> build.rs 假失败（LINUX_EXIT=101），只能靠独立探针 crate（`.tmp-probe-linux-cursor`，gitignored）
> + 反证（注入 `conn.clone()` → 101 报 E0599）——**没有探针，这个 bug 会一路带到 Linux 发版**。
> ⑦ **磁盘口径三端统一（v1.2.12 原生内容，不属桌宠整改）**：`system_load/` 三端一律
> `used = total - available_to_user`。此前 Linux 用 `f_bavail`（对的）、macOS 用 `f_bfree`
> （含 root 保留块）、Windows 用第 3 出参 `lpTotalNumberOfFreeBytes`（未扣配额），后果是同一块
> 默认 5% root reserved 的 ext4 在 Linux 上会比另两端**显示得更满**。⚠️ 这是**用户可见数值变化**，
> 也正是它不并入 v1.2.11 的原因（见 [`RELEASE.md`](RELEASE.md)）。多盘枚举（`DiskVolume` +
> 三端 `ffi_read_disks`，macOS 侧靠 `getfsstat` + 「类型/挂载点/只读位」三重过滤避开 APFS 同容器子卷）
> 当时 v1.2.12 尚未接前端消费方；当前 `get_disk_volumes` 与设置页选盘已接入，历史 `#[allow(dead_code)]` 已移除。
> **验证**：`cargo test --lib` **61 passed / 0 failed / 5 ignored**（本批次 +10：`window_bounds` 7 例、
> `pet/drag` 3 例）/ `vue-tsc --noEmit` 零错误 / `cargo fmt -- --check` 干净（本轮 fmt 只重写两个新文件，零附带改动）/
> `cargo clippy --lib -- -D warnings` **62 条 = 批次 0 基线，本批次新增 0**（`drag.rs` 首版自带的 3 条已修）；
> Linux 分支走上述探针（正证 exit 0 + 反证 exit 101）。
> IPC 对账 **91 = 91**（48 commands + 22 screenshot + 14 pet〔窗口/菜单 9 + 命中 3 + 拖拽 2〕
> + 3 float_window + 3 app_update + 1 float_glass）；⚠️ 89→91 是**重新数出来的**，不是照文档递推。
> 当前 v1.2.16 仍为 **99 = 99**（55 commands + 21 screenshot + 17 pet + 2 float_window + 3 app_update + 1 float_glass），在 v1.2.13 的 94 之上加键盘统计 5 条（`get_rules` → `get_rules_page` 只是改名，净 0）；「定义 99」按各文件 `#[tauri::command]` 求和、与 `generate_handler!` 注册项数一致（源码里另有 2 处该字符串出现在注释中，须排除）。v1.2.15 / v1.2.16 均只改既有命令内部行为，**净 0**。
> 真机验收（发版前必做）：Windows 拖动桌宠后运行日志 grep `原生拖拽不可用` **0 命中**；
> 杀进程重启后桌宠按上次位置出现；把持久化位置手改 `(-5000,-5000)` 重启应落回可见区；
> macOS 三条用例（快速横甩 400px 且光标一度离开宠物矩形 / 帧延迟对比 / 拖拽中光标出体后穿透态正确）。
> 同批交付的 v1.2.11 内容（**该版号从未发布**，v1.2.12 是在其 WIP 之上继续改，两版合并出包）：
> 应用内自动升级
> （新模块 `app_update.rs`，仅 Windows NSIS / Linux AppImage；macOS 主动关闭、deb/rpm 不参与）
> + 截图链路两个 P0（截完图进程消失 / 首次截图半屏，详见 RELEASE.md §3.4）
> + macOS「辅助功能已授权却报未授权」三层修复 + updater 依赖钉 `=2.12.0` + CI 出 `latest.json`
> （`includeUpdaterJson` 才是真实输入名，`uploadUpdaterJson` 不存在会被静默忽略）
> + `.gitignore` 的 `scripts/` 锚定为 `/scripts/`；IPC 85→89。
> 上一版 v1.2.10：macOS 交互体验专项（浮窗浅色反色 / 高度单一源 / 托盘 template 图 /
> 更新检测三成因 / 权限弹窗 / 材质层泄漏 + 权限中心 + conf 补 x/y），Windows / Linux 零功能改动。

---

## 1. 项目一句话

跨平台应用使用时长追踪（macOS / Windows / Linux），对标 iOS「屏幕使用时间」。**数据 100% 本地（SQLite bundled），零上传，隐私优先**。

栈：**Tauri 2 + Rust + Vue 3 + TypeScript + Vite + Chart.js 4 + vue-i18n 9**。当前版本 **v1.2.16**（详见 [`RELEASE.md`](RELEASE.md)）。

> ⚠️ 本节版本号在 v0.7.0 → v0.7.5 期间**长期未更新**（曾停留在 v0.7.0），与 `tauri.conf.json` 脱节。
> 版本号唯一真实来源是 **`src-tauri/tauri.conf.json` 的 `version`**，改版本时务必回来同步本节。

---

## 2. 三层架构

```
┌─────────────────────────────────────────────────────────────────┐
│  Renderer (Tauri WebView, Vue 3 frontend)                       │
│  - 主窗口 Dashboard / Trends / Rules / Settings                 │
│  - 桌宠独立 webview: PetWindow → PetSkinRenderer → PetSkin      │
│  - 截图独立 webview: CaptureOverlay（冻结帧 + 选区 + 标注 + 工具栏）│
│  - API 抽象: src/api/*（tracker / config / db / screenshot 包装）│
└────────────────────┬────────────────────────────────────────────┘
                     │ Tauri IPC (snake_case 入参 → camelCase 参数 / 原样返回值)
┌────────────────────┴────────────────────────────────────────────┐
│  Core (Rust, src-tauri/src)                                     │
│  - commands.rs: 主 IPC 命令路由（+ pet/ 子模块的桌宠窗口/菜单命令）                    │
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
| `commands.rs` | 主 IPC 命令路由（55 个 `#[tauri::command]` 在本文件）；`lib.rs` 的 `generate_handler!` 合计注册 **99** 个 = 本文件 55 + `screenshot/` 21 + `pet/` 17 + `float_window.rs` 2 + `app_update.rs` 3 + `float_glass.rs` 1 | 前端 `api/*` 必须对齐字段名 |
| `lib.rs` (~700 行) | Tauri Builder、插件注册（含 `tauri-plugin-global-shortcut`）、`generate_handler!` 命令注册、系统托盘（含「截图」菜单项） | **新命令必须在此注册**，否则 invoke 报不存在 |
| `tracker/{macos,windows,linux}.rs` | 平台采样器（10s tick） | 跨平台数据一致性 |
| `tracker/mod.rs` | trait 抽象 + 后台循环 | — |
| `tracker/platform.rs` | `RawApp` 跨平台原始数据结构 | `classifier.rs` 入参 |
| `db/mod.rs` (~1236 行) | SQLite 连接池 + schema 管理 + 迁移队列 | 数据库迁移 |
| `db/models.rs` | 所有 DTO（前后端对接处，含 `ScreenshotOut`） | `src/types.ts` |
| **`classifier.rs`** (~181 行) | **分类规则引擎（纯逻辑，不依赖 DB）**：给定 `classification_rules` 规则 + 应用 → 分类 id。规则由上层内存缓存后传入 | 规则匹配语义。**`pattern` 与 `value` 两侧都必须小写化**，否则 `equals` 永不命中（v0.6.2-beta.17 踩坑） |
| `categorizer.rs` (~347 行) | 兜底自动归类：本地字典（60+ 软件）+ Wikipedia API + LRU 缓存 → `other`。**同步实现！** | 采样循环性能 |
| **`screenshot/`** | **v0.8.0 新增**：`ScreenshotState`（缓存帧 / 隐藏窗口记录 / 配置）+ `begin_capture`（隐自身→延时→`xcap` 抓主屏→显示 capture 窗）+ `screenshot_frame`（下发整屏 PNG 给遮罩窗）+ `screenshot_commit`（解码前端合成 PNG→剪贴板/保存→FIFO 清理→恢复窗口）+ `shortcut::apply`（`screenshot/mod.rs`）。**v0.8.1**：+`ocr.rs` 取字（Windows WinRT `Windows.Media.Ocr`，离线；`tidy_text()` 去中文单字间空格） | 截图主流程。**合成（裁剪/标注/圆角/阴影）已移交遮罩窗 canvas**，本模块只做编解码与落地；改这里不影响导出画质。**OCR 必须在 `spawn_blocking` 里跑**：COM 初始化与 WinRT 调用要求同线程 |
| **`pet/hit_mask.rs`** | **v0.8.0 新增**：桌宠点击穿透。持 32×32 alpha 命中网格，55ms 轮询全局光标（Win `GetCursorPos` / macOS `CGEventGetLocation` / Linux `x11rb query_pointer`），仅命中状态翻转时切换 `set_ignore_cursor_events`。**v1.2.12（整改 1.4）**：三平台 `cursor_logical` 改 `pub(crate)` 供拖拽循环复用；Linux 分支加 **X 连接缓存**（`thread_local!` + `Arc<RustConnection>`，失效即弃、下轮重连）—— 旧写法每次调用都新建连接，被轮询以 ~18Hz 触发。<br>⚠️ `RustConnection`（x11rb 0.13.2）**没有实现 `Clone`**，`conn.clone()` 在 Linux 上直接编不过；该分支只能靠 `.tmp-probe-linux-cursor` 探针交叉 check（整包交叉 check 会被 libdbus-sys 的 build.rs 假失败） | 桌宠点击可交互性；误改会导致「点不到 / 挡路」；拖拽循环的光标读取也走这里 |
| **`pet/drag.rs`** | **v1.2.12 新增（整改批次 2）**：三平台统一的桌宠拖拽循环。`begin_drag` 起一条 8ms 线程，读**全局光标**（不再依赖 webview 收到 pointermove）自己 `set_position`，两轴位移都 <4px 时不发；`end_drag` 停循环并回传最终逻辑位置给前端写持久化。会话号 `generation` 让新的 `begin_drag` **接管**旧循环 | 桌宠拖拽流畅性。<br>⚠️ 循环里**不得出现窗口 getter**（`outer_position()` 等）：getter 走「发事件 + 阻塞等回」，在非主线程上会把主线程拖住；`set_position` 则是投递到主线程执行，安全。详见本文件 §9 |
| **`pet/state.rs`** | 桌宠状态 SQLite 单键 JSON 持久化。`load_pet_state` 在缺行时校验并幂等插入旧 localStorage 快照；`save_pet_state` 校验后 UPSERT。备份 DTO 增加可选 `pet_state` | 解决桌宠开关/位置/喂食记录不进备份的问题；跨窗口实时同步仍走 localStorage，避免事件早于 SQLite 写入 |
| **`window_bounds.rs`** | **v1.2.12 新增（整改 1.3）**：跨窗口共用的离屏几何 util（`monitor_rects` / `rect_visible` / `offscreen_target` / `clamp_to_visible_area` / `rect_from_logical`）。判「可见」要**两轴各 ≥1/3 重叠**；`offscreen_target` 是纯函数，便于单测 | 悬浮指标条与桌宠的位置恢复；改阈值会让 v1.2.1 那类 `(-695,159)` 陈旧坐标重新放行 |
| **`system_load/`** | **v0.7.5 新增**：`MetricsSampler` 统一指标采样器，产原始系统指标（CPU / 内存 / 磁盘 / 网速，1s 采样、磁盘 30s 缓存）。**三端统一**只由「悬浮指标条」展示（v0.7.11 起；原 macOS 菜单栏文字指标 `set_title` 已整体移除）。**v0.8.0**：`fullscreen.rs` 补 macOS 真全屏识别（`CGWindowListCopyWindowInfo` + `CGDisplayBounds`）。**v1.2.13**：网络采样按硬件接口优先、无硬件时虚拟兜底，并对每个接口独立差分；VPN/虚拟网卡不再与物理网卡重复累计，新接口历史计数也不会形成瞬时尖峰；`network_status` 另提供原生链路/介质/频段缓存与用户可选的 HTTPS p50/p95、jitter、失败率，IPC 不等待网络，探测失败不代表整台设备断网 | 悬浮条网络组展开详情；质量探测默认关闭，收起详情或隐藏浮窗后不再发起新请求 |
| `logging.rs` | 统一日志订阅器 | 日志路径 / 级别 |

> **`classifier.rs` 与 `categorizer.rs` 是两个不同东西**，勿混淆：
> `classifier` 按**用户定义的规则**匹配（纯计算、可单测）；`categorizer` 是规则都没命中时的**兜底**
> （本地字典 → 联网 Wikipedia → `other`），且**必须保持同步实现**（v0.4.1 死锁教训，见 §9）。

### 3.2 前端结构（src/）
| 目录 | 职责 |
|------|------|
| `src/api/` | Tauri invoke 的薄封装（tracker / config / db / screenshot） |
| `src/views/` | 主窗口 4 个页面（Dashboard/Trends/Rules/Settings） |
| `src/components/` | 共用组件（Chart 系、AppIcon、DailyBarChart 等） |
| `src/pet/` | **桌宠子系统**（独立 webview） |
| `src/screenshot/` | **截图子系统**（独立 `capture` webview，`CaptureOverlay.vue`） |
| `src/lib/` | 通用工具（logger、format 等） |
| `src/types.ts` | **前后端对接**类型（snake_case 镜像 Rust struct） |

### 3.3 桌宠子系统（src/pet/）

桌宠是独立透明置顶 webview，与 `main` 主窗口经 Tauri 全局事件 + `localStorage` 跨窗口同步（见 §7.4）。当前共 5 个窗口：`main`、`pet`、`pet-menu`、`float`、`capture`。
```
src/pet/
├── PetWindow.vue               ← 桌宠根：启动恢复 / 交互 / 皮肤路由 / 命中网格
├── PetMenuWindow.vue           ← 独立右键菜单窗口根
├── components/
│   ├── PetSkinRenderer.vue      （皮肤路由器）
│   ├── PetContextMenu.vue       （状态 / 喂食 / 皮肤 / 菜单拖动）
│   ├── PetBubble.vue            （气泡）
│   └── PetSpriteEditor.vue      （表情与皮肤编辑器）
├── composables/
│   ├── usePetDrag.ts            （越阈值后交 Rust 全局光标拖拽循环）
│   ├── usePetCursorPassthrough.ts（透明背景与初始穿透态）
│   ├── usePetHitMask.ts         （32×32 alpha 命中网格）
│   ├── usePetInteractions.ts    （单击 / 双击 / 长按）
│   ├── useForegroundWatcher.ts  （前台应用 → 自动状态）
│   ├── usePetBadges.ts          （自定义表情跨窗口同步）
│   ├── usePetBubble.ts          （气泡文案与随机间隔）
│   └── useSystemOverloadWatcher.ts（系统过载 → 升温）
├── engine/                     （stateMachine / appToState / stateIcons）
├── config/                     （中英文气泡词条）
├── stores/petStore.ts          （状态 + localStorage 持久化）
├── types.ts
└── skins/                      ← 注册表模式：内置 popmart3d / spiderman
    ├── types.ts
    ├── registry.ts
    ├── index.ts
    ├── popmart3d/              （Pop Mart 3D 熊猫）
    │   ├── PopMartPandaPet.vue
    │   └── assets/            （14 个文件：single / transparent / body / eyes / mouth /
    │                           nose / frame-0~5 待机帧 / reference.jpg / debug-stack）
    └── spiderman/              （蜘蛛侠）
        ├── SpiderManPet.vue
        └── assets/            （10 个：frame-0~5 + pose-{hero,swing,web,crouch}）
```

> 早期"4 层精灵拼贴"（body/eyes/mouth/nose 分别切图）因切片羽化导致五官割裂，已废弃；现行方案为**单张透明 PNG + 表情/姿势精灵叠加**。旧规格 `docs/pet-assets-manifest.md` 已从仓库移除（仅本地保留）。

> ⚠️ **本节文件树曾滞后于实际结构**（2026-09-04 同步）：此前未收录 `PetMenuWindow.vue`、
> `PetBubble.vue` 与 `usePetBadges` / `usePetBubble` / `useSystemOverloadWatcher` 三个 composables；
> 且 `popmart3d` 描述为"单张透明 PNG"，实际目录含 14 个素材文件（v0.7.1 为修复"皮肤源码资产
> 缺失入库"而补齐）。**以实际目录为准。**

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

### 4.2 桌宠状态联动
```
tracker.current() 每 2s 轮询
    ↓
composables/useForegroundWatcher.ts
    ↓ 匹配规则 engine/appToState.ts
petStore.setState(newState)
    ↓ reactive 传播
PetWindow.effectiveState (computed)
    ↓ props
PetSkinRenderer.state
    ↓ :is 动态组件
当前激活皮肤的 renderer(state)
```

### 4.3 皮肤切换（v0.6.2 NEW）
```
用户在右键菜单点击"Pop Mart 3D"
    ↓
PetContextMenu.onPickSkin('popmart-3d')
    ↓
skinRegistry.setActive('popmart-3d')
    ↓ 持久化 localStorage['screentime-pet-skin']
    ↓ notify listeners
PetSkinRenderer.watchEffect → skinTick++
    ↓ :key 强制重建 <component :is>
新皮肤的渲染器接管渲染
    ↓
旧皮肤的实例被销毁（无资源需清理，皮肤组件目前无状态）
```

---

## 5. IPC 契约（当前工作区 99 个命令；v1.2.12 发布版 91 个）

Rust 端在 `commands.rs` / `pet/` 定义，**在 `lib.rs` 的 `generate_handler!` 注册**；前端通过 `src/api/*` 调用。**改 IPC 必须同时改两端，并记得注册。**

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
| 数据管理 | `export_all` / `import_data` / `prune_data` / `backup_and_prune_device` / `get_backup_config` / `save_backup_config` / `run_backup_now` | 导出导入、清理、本地自动备份 |
| 多设备 | `get_devices` / `list_devices_with_stats` | 多设备合并 |
| 桌宠（`pet::`） | `create_pet_window` / `show_pet_window` / `hide_pet_window` / `move_pet_window` / `set_pet_cursor_passthrough` / `create_pet_menu_window` / `show_pet_menu_window` / `hide_pet_menu_window` / `move_pet_menu_window` | 桌宠窗口 + 右键菜单窗口（共 9 个） |
| 桌宠命中与全局鼠标（`pet::hit_mask`） | `set_pet_hit_mask` / `set_pet_drag_lock` / `clear_pet_hit_mask` / `primary_button_down` | 32×32 alpha 命中网格 / 拖拽锁 / 清空 / 全局左键状态（共 4 个）。最后一个用于悬浮条等待原生拖拽真正松手。 |
| 桌宠状态（`pet::state`） | `load_pet_state` / `save_pet_state` | SQLite 单键 JSON 持久化；缺行时幂等迁移 localStorage，导出/导入包含 `pet_state`。 |
| 桌宠拖拽（`pet::drag`，**v1.2.12**） | `begin_drag` / `end_drag` | 三平台统一的 **Rust 侧拖拽循环**：`begin_drag{grabDx,grabDy}` 记抓取偏移并起 8ms 循环（读全局光标搬窗），`end_drag` 停循环并回传**最终逻辑位置**（前端据此写持久化）。<br>⚠️ `end_drag` 回的是循环自己记的最后一个目标值，**不是** `outer_position()` 的查询结果 —— `set_position` 异步投递，刚投出去的几帧还没落到 NSWindow，去问会拿到历史值，写进持久化就是「拖完回跳」的老毛病。**入参是 camelCase**（Tauri v2 的 `snake_case` 参数 ↔ JS `grabDx`）。 |
| 截图（`screenshot::`） | `screenshot_get_config` / `screenshot_set_config` / `screenshot_trigger` / `screenshot_trigger_delayed` / `screenshot_cancel_countdown` / `screenshot_frame` / `take_capture_ready` / `screenshot_commit` / `screenshot_cancel` / `screenshot_list` / `screenshot_delete` / `screenshot_delete_many` / `screenshot_reveal` / `screenshot_thumbnail` / `screenshot_dir` / `screenshot_ocr` / `screenshot_copy_text` / `ocr_engine_info` / `screenshot_permission_status` / `screenshot_request_permission` / `screenshot_open_permission_settings` | 配置、触发/延时、冻结帧、提交/取消、历史、OCR、引擎信息与 macOS 权限，共 **21** 个。`screenshot_commit` 必须携带 `captureSeq` 并通过活动帧校验与 single-flight 锁，过期/重复提交不得产生副作用。 |
| 系统指标 | `get_system_metrics` / `get_disk_volumes` / `get_network_status` / `get_network_probe_config` / `set_network_probe_config` / `get_status_bar_config` / `set_status_bar_config` | CPU/内存/磁盘/网速与网络详情；磁盘查询不推进网络差分基准，质量探测默认关闭且后台单飞（共 7 个） |
| 键盘输入（**v1.2.14**） | `get_keyboard_summary` / `get_keyboard_stats` / `get_keyboard_config` / `set_keyboard_enabled` / `clear_keyboard_stats` | 物理按键次数（USB HID usage id 作跨平台键位标识）按 `设备 + 自然日 + 键位` 聚合，**不落文字、顺序、时间戳与应用归属**。默认关闭；查询前先 flush 内存待写桶，所以概览卡与热力图在新按键后 ≤1s 见数（共 5 个）。**v1.2.15**：`get_keyboard_stats` 的 `period` 支持 `day`（选定某天的热力与 Top 键位），并回显 `period` + `last_key_id` / `last_key_seq`（进程内最近按下的键位与自增序号，只用于热力图闪烁，重启即清零）。 |
| 悬浮指标条（`float_window::`） | `move_float_window` / `resize_float_window` | 位置与尺寸（共 2 个；显隐由 Rust 统一控制，无 show/hide IPC） |
| 权限 | `check_permissions` / `open_privacy_settings` / `restart_app` / `reset_permission` / `reset_screen_capture_permission` | macOS 辅助功能、屏幕录制、重启与按服务重置（共 5 个）。`check_permissions` 返回 `{ accessibility, screen_capture }`，屏幕录制沿用双信号口径。 |
| 环境 | `check_webview2` / `open_webview2_download` / `reveal_path` | Windows WebView2 检测等 |
| 元 | `check_for_update` / `auto_check_update` / `dismiss_update` / `open_url` / `export_logs` / `get_log_size` / `get_log_dir` | 版本告知、自动检查/忽略与日志导出（共 7 个） |
| 应用内升级（`app_update::`，**v1.2.11**） | `app_update_supported` / `check_app_update` / `install_app_update` | Tauri 官方 updater（ed25519 验签）。**与上面的 `check_for_update` 是两套并存的东西，别混用**：`check_for_update` 只「告知」有新版本并跳浏览器（macOS / deb / rpm 只能走这条）；`app_update::*` 才真正下载并安装（仅 Windows nsis / Linux AppImage）。<br>平台门控在 `install_supported()`：`bundle_type()` 是打包时 patch 进二进制的静态变量，**开发态为 `None`**，所以 `cargo run` 下判为不支持 —— 这是保守且正确的行为，不是 bug。<br>⚠️ **Windows 装完进程立即退出**（upstream `install_inner` 在 `ShellExecuteW` 后直接 `process::exit(0)`），`install_app_update` 的 Promise 永不 resolve，前端不得写「安装成功」提示；Linux 则由 Rust 侧装完调 `app.restart()`。 |

完整列表（权威）：`src-tauri/src/lib.rs` 的 `.invoke_handler(tauri::generate_handler![...])`。

> ⚠️ **本节曾长期与实际代码不符**，以下旧写法会直接报「命令不存在」，勿再沿用：
> `list_rules` → 实际 `get_rules`；`get_today_summary` → 实际 `get_overview`；
> `get_app_summaries` → 实际 `get_app_ranking`；`set_pet_passthrough` → 实际 `set_pet_cursor_passthrough`；
> `get_log_path` → 实际 `get_log_dir`。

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
| `settings` | key(TEXT PK), value | 简单键值配置（autostart、截图配置、设备名 `device_name:{id}`、**桌宠状态 `pet_state`**、更新节流戳等） |
| **`screenshots`** | id, file_name, width, height, bytes, created_at, device | **v0.8.0 新增**：截图历史元数据（文件实体在 `<app_data_dir>/screenshots/`，FIFO 超限移入系统回收站；索引 `idx_screenshots_created`） |

**注意**：桌宠状态自 **v1.2.12 起已迁 SQLite**（`settings.pet_state`，见 `pet/state.rs`：SQLite 为唯一真源，localStorage 仅作首次迁移来源，幂等 `set_setting_if_absent`）。~~daily_summaries 日聚合缓存表~~ 为死表（v1.2.5 停写），**v1.2.16 迁移 v1 已 DROP**。**schema 变更机制（v1.2.16 起）**：`sql/schema.sql` 只承载幂等基线（只加不删）；破坏性/一次性变更在 `db/mod.rs::migrate()` 追加 `if version < N` 块并盖 `PRAGMA user_version`，每个迁移恰好执行一次。

---

## 7. 桌宠皮肤系统（v0.6.2 解耦）

### 7.1 接口契约
```ts
interface PetSkinManifest {
  id: string;                          // 例 'popmart-3d' / 'spiderman'（当前内置两套皮肤）
  name: string;                        // UI 展示名
  version: string;
  description?: string;                // tooltip 用
  renderer: Component<{ state: PetState }>;  // 必须接 state prop
  decorations?: Partial<Record<PetState, string[]>>;  // 可选
}
```

### 7.2 渲染协议
```
PetWindow.vue
  └─ <PetSkinRenderer :state :is-dragging :class="animClass" />
       └─ <component :is="skinRegistry.active().renderer" :key="skinTick" :state />
            └─ 每个皮肤声明自己的 state 响应逻辑（props 透传）
```

`is-dragging` 和 `animClass` 通过 Vue `inheritAttrs` 自动落到皮肤根元素，**所有皮肤自动继承点击动效和拖拽状态**。

### 7.3 解耦边界（"不要影响"清单）

修改以下文件**不会**影响新皮肤机制：
- 任何已有的 `components/Pet*.vue`（PetCanvas/Body/Layer/SpriteEditor/PreviewStage）
- `engine/*`
- `composables/*`
- `stores/petStore.ts`
- `types.ts`

修改这些**只影响皮肤层**（无需改前端主流程）：
- `skins/<name>/*`
- `skins/registry.ts`（接口扩展时）
- `skins/index.ts`（注册新皮肤时）

修改这些**影响所有皮肤**（慎动）：
- `components/PetSkinRenderer.vue`（协议）

### 7.4 多窗口状态同步（跨 webview 陷阱）

桌宠涉及 3 个 Tauri 窗口 / webview：`main`（设置）、`pet`（桌宠本体）、`pet-menu`（右键菜单）。**每个 webview 各持一份 `petStore` 模块级实例**（仅 `localStorage` 共享），彼此不自动同步。跨窗口同步靠 Tauri 全局事件 + `petStore.reload()` 重读 `localStorage`：

| 事件 | 触发方 | 监听方动作 |
|------|--------|------------|
| `pet-skin-changed` | Settings 切皮肤 | PetWindow / pet-menu 调 `skinRegistry.reloadActive()` |
| `pet-custom-updated` | 编辑器改表情/素材 | PetWindow `reloadBadges` / `reloadConfig` |
| `pet-store-updated` | 菜单改状态/喂食/位置 | PetWindow `petStore.reload()`（不读 `state`，避免覆盖前台自动状态） |

> 改任何"某窗口写 store、另一窗口需看到"的逻辑，必须广播对应事件并在目标窗口 `reload`，否则出现"菜单操作桌宠不反应"类 bug。

### 7.5 拖拽与渲染性能

- **拖拽跟手**：三端统一由 `pet/drag.rs` 的 8ms Rust 循环读取全局光标并移动窗口；前端只提交抓取偏移和会话序号，松手按最后目标持久化，不使用 `startDragging()`。
- **透明置顶窗性能**：投影/滤镜**绝不**与 `transform` 动画放在同一元素（filter 会破坏 GPU 合成层，每帧重算投影）；投影放静态 `img` 层一次性光栅化，动画元素只做 `transform`。升温/抖动用 `transform` 抖动而非 `hue-rotate` 滤镜。

---

## 8. 扩展指南

### 8.1 新增一个宠物皮肤
```bash
1. mkdir src/pet/skins/<my-skin>/
2. 创建 <MySkin>.vue（含 <script setup> export default { props: { state: PetState } }）
3. 创建 assets/（背景图、装饰浮层等）
4. 创建 index.ts:
      import type { PetSkinManifest } from '../types';
      import MySkin from './MySkin.vue';
      export default { id: 'my-skin', name: 'My Skin', version: '0.x', renderer: MySkin };
5. 在 src/pet/skins/index.ts 加一行：skinRegistry.register(myManifest);
6. 完成。自动出现在右键菜单"皮肤"切换区。
```

### 8.2 新增一个"类似桌宠"的小部件（如待办、便签、番茄钟）
建议照搬 `skins/` 的模式，扩展为 `widgets/`：
```bash
src/widgets/
├── types.ts                 // WidgetManifest 接口
├── registry.ts              // 同样的注册模式
├── index.ts                 // 引导
├── todo/                    // 待办小部件
├── pomodoro/                // 番茄钟
└── ...
```

**接口契约**（建议初稿）：
```ts
interface WidgetManifest {
  id: string;
  name: string;
  size: { width: number; height: number };
  mount(el: HTMLElement, ctx: WidgetContext): void;
  update?(state: object, ctx: WidgetContext): void;
  unmount?(el: HTMLElement): void;
}
```

桌宠是"悬挂在桌面的任意 webview"，未来 widget 可走**同一 Tauri 窗口 + 同一 PetWindow 协议**，只是渲染层挂不同组件。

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
| 自定义表情统一走 `usePetBadges` + `pet-custom-updated` | 多 webview 各自持有独立 JS 状态，必须显式跨窗重读；旧 2D sprite 链路已移除 |
| 非主线程的循环里**只准投递、不准查询**窗口状态（`set_position` 可以，`outer_position()` 不行） | tauri-runtime-wry 2.11.4 `send_user_message`（lib.rs:235-255）在主线程**内联执行**、否则 `proxy.send_event` **fire-and-forget**；而 `getter!`/`window_getter!`（:197-211）一律「发事件 + `rx.recv()` 阻塞等回」。拖拽循环（`pet/drag.rs`）因此在 `set_position` 之后**绝不**回读窗口，收尾位置用循环自己记的目标值（v1.2.12） |
| 桌宠拖拽期窗口保持 100% 静态（`.is-dragging :deep(*){animation:none}`） | v0.9.0 为 DWM 重合成抖动加的；为做拖拽动画拆它会当场复现「拖动时整窗抽搐」 |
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
    ├── commands.rs      ← 主 IPC 命令路由（55 个）+ float_window（2）+ pet/（17）+ screenshot/（21）+ app_update（3）+ float_glass（1）= 99
    ├── pet/             ← 桌宠 Rust 端（window / menu_window / hit_mask / drag）
    ├── screenshot/      ← v0.8.0 截图 Rust 端（mod：捕获 / 下发整屏帧 / 解码落库 / 快捷键；合成在前端 canvas）
    ├── tracker/         ← 平台采样（mod / platform / macos / windows / linux）
    ├── db/              ← SQLite（mod 1236 行 / models）
    ├── classifier.rs    ← 分类规则引擎（纯逻辑，不依赖 DB）
    ├── categorizer.rs   ← 兜底归类：字典 + Wikipedia + LRU（必须同步实现）
    ├── system_load/     ← 系统指标采样（mod / macos / linux / windows / metrics / network / fullscreen），三端统一由悬浮指标条展示
    ├── logging.rs
    ├── window_bounds.rs  ← v1.2.12 离屏几何 util（float_window 与 pet 共用；可见性判定 + 回落坐标）
    └── error.rs

src-tauri/capabilities/
├── default.json         ← 主窗口（main）权限集
├── pet.json             ← 桌宠窗口；拖拽走 Rust 循环，不需要 `allow-start-dragging`；含日志权限
├── pet-menu.json        ← 桌宠右键菜单窗权限集；含日志权限
├── float.json           ← 悬浮指标条（保留原生 `allow-start-dragging`）；含日志权限
└── capture.json         ← v0.8.0 截图窗口（capture）权限集；含日志权限

src/
├── App.vue              ← 主窗口 / 桌宠 / 截图 分支根
├── types.ts             ← DTO 镜像（snake_case，Rust struct 原样）
├── api/                 ← invoke 包装 + mock（无 Tauri 环境调试用；含 screenshot.ts）
├── views/               ← 主窗口 4 页（Settings 最重）
├── components/          ← 通用组件 + 图表
├── pet/                 ← 桌宠子系统（含 skins/ 两套皮肤）
├── screenshot/          ← v0.8.0 截图子系统（CaptureOverlay.vue）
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
> 当前仓库三份（windows / linux / macos job）为 **v1.2.16 的文案**，逐字节相同（各 **1612 字节 / 16 行**，
> SHA256 `b50c6378df5779083da0d6cad498ea40da5168317a6e2637db5fa9e5f4c82e11`）。
> 每次发版前必须手动替换为本版内容，否则线上 Release Notes 显示旧版本的内容。
> 模板与完整流程见 [`RELEASE.md`](RELEASE.md) §3.1 / §5。

---

**遇到不确定**：先读本文件 §3 模块地图 + §8 扩展指南，再动手改。改完务必补 §10 注释与修改历史。
