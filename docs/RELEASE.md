# ScreenTime Pro — 发布规范（RELEASE）

<!--
修改历史：
  - 2026-12-01 @v1.2.15: 发布轮 - 版本号同步到 1.2.15（Cargo.toml 按 §1.2 刻意不动）；三份 `releaseBody`
    统一为 v1.2.15 口径（逐字节相同，1426 字节 / 16 行 / SHA256 `dadb28e6…c78e`），§7 表首行加本版留底，
    IPC 仍 **99**（本轮只加返回字段），测试基线 139 → **145**。
  - 2026-12-01 @v1.2.15: 发版 - tag `v1.2.15` 落在 `6221ca0`，发版 run `46610855089`。**attempt 1 的 windows
    作业失败**：`tauri build` 下载 NSIS 插件 `nsis_tauri_utils-v0.4.1.dll` 时 GitHub 资源 CDN 返回 618，
    同作业的 `vue-tsc` / `vite build` / Rust 编译全部通过 → 判定为偶发网络故障而非代码缺陷。对同一 run
    完整重跑（Release 已存在，走「Found release → 上传资产」路径，不产生重复/草稿 Release），attempt 2
    四作业全绿、资产由 7 补到 **10**、`latest.json` 生成。⚠️ 遗留脆弱点（本轮未动）：该 dll 每次出包
    都在构建时现下载且无重试/缓存，CDN 抖动即让发版失败，建议后续在 build.yml 加 `actions/cache` + 重试。
  - 2026-11-04 @v1.2.13: 新增 - 发布候选版本同步；三份 releaseBody 统一为 v1.2.13（41 行 / 2519 字节 / SHA256 `7d717dad…`），补 CI 验收边界。
  - 2026-10-30 @v1.2.13: 修复 - 三端网络采样去重与按接口差分；releaseBody 更新为 42 行 / 2665 字节 / SHA256 `74cb3de5…`，测试数同步为 72。
  - 2026-10-30 @v1.2.13: 修复 - 导出死锁、计时、平台采集、截图与前端并发问题；独立磁盘查询使 IPC 达 92，测试达 77，releaseBody 更新为 47 行 / 3364 字节 / SHA256 `69943126…`。
  - 2026-10-30 @v1.2.13: 新增 - 网络详情与可选双端点质量探测；IPC 达 95，测试达 94，releaseBody 更新为 49 行 / 3691 字节 / SHA256 `98db20fb…`。
  - 2026-10-30 @v1.2.13: 修复 - 二次审计回归清零并移除无消费者 show_float_window；IPC 达 94，测试达 106，releaseBody 更新为 50 行 / 3936 字节 / SHA256 `d669c88d…`。
  - 2026-10-30 @v1.2.13: 优化 - 网络详情增加 IP/地区、ICMP 丢包率、状态色与动画，采样改为预热/稳定/退避；发布文案精简为 13 行 / 780 字节，测试达 111。
  - 2026-09-04 @v0.7.5: 新增 - 补写本文件。此前 README（§下载/Release、§版本历史与发布规范）
    与 docs/ARCHITECTURE.md（§11 文件清单）均引用 `docs/RELEASE.md`，但该文件从未入库：
    根因是 .gitignore 第 38-40 行 `docs/*.md` + `docs/**/*.md` 整体排除，仅白名单了
    `!docs/ARCHITECTURE.md`。本文件已同步在 .gitignore 追加 `!docs/RELEASE.md` 例外，
    否则写了也会被 git 忽略（这是本文件"消失了还被引用"的直接原因）。
  - 2026-09-04 @v0.7.5: 修正 - ARCHITECTURE §5 与 README 中"完整列表见 RELEASE.md"一类
    交叉引用，统一指向本文件；本文件与 README 版本历史表保持一致。
  - 2026-09-14 @v0.7.11: 修正 - 头部「最后更新」推进至 v0.7.11；示例版本号（0.7.5 / 0.7.10）
    统一为当前版；§3.1 删除已失效的「三份 releaseBody 仍是 v0.7.0 旧文案」表述（现为 v0.7.11 文案）；
    产物文件名由连字符更正确为点号（`ScreenTime.Pro_*`）；§7 版本历史表由止于 v0.7.5 补齐到 v0.7.11。
  - 2026-09-16 @v0.8.0: 修正 - 头部「最后更新」推进至 v0.8.0；示例版本号统一为 0.8.0；
    §3.1 现值说明更新为「v0.8.0 文案」；§7 版本历史表补 v0.8.0 行（截图 + 桌宠点击穿透）。
  - 2026-09-18 @v0.9.0: 修正 - v0.9.0 三端正式发布后对账；§3.1 现值说明由「v0.8.0 文案」更新为
    「v0.9.0 文案」；§7 版本表补 v0.8.2 行与 v0.9.0 行（取字增强引擎 + 桌宠拖拽/隐藏语义修复 +
    资源分发分平台）；记录 CI 三端全绿与 GitHub Release 6 资产。
  - 2026-09-18 @v0.9.0（**重切**）: 修正 - 发现首发版对 macOS / Linux 的取字链路不可用（3 个 P0），
    修复后**删除并重切同名 v0.9.0**（tag / Release 双端重建）；新增 §4.1「重切同名版本」操作步骤；
    §3.1 现值说明补「三份 releaseBody 已并入 macOS 系统 Vision 与 mac / Linux 取字修复」；
    §7 版本表 v0.9.0 行补重切说明。
  - 2026-09-18 @v0.9.0（**重切发布完成**）: 新增 - §4.2「CI 建 Release 会 403 —— 必须先建 Release
    再让 CI 上传」（含 `Resource not accessible by integration` 根因、run 权限冻结、`POST /releases`
    + `target_commitish` 自动建 tag 并触发 CI、以及误探测会把已发布版转草稿的危险）；
    修正 §4.1 中「CI 面对已存在 Release 行为不确定 → 必须删掉重建」的旧判断（实测 CI 走
    「找到既存 Release → 上传」且三次成功）；§3.1 补重切实测资产体积（MiB 口径）；
    §7 v0.9.0 行补 tag/commit 与两端 Release id、资产数与体积。
  - 2026-10-27 @v1.2.11: 新增 - §3.3「`latest.json` 与自动升级」（updater 版本边界、`includeUpdaterJson`
    输入名的真伪、`pub_date` 严格 RFC3339、`updater-json` job 的三条硬约束、私钥托管红线）。
    头部推进至 v1.2.11 并压缩 v1.2.10 为一行；§3.1「当前 releaseBody 现值」更新为 **v1.2.11**
    （49 行 / 5052 字节 × 3 份逐字节相同，SHA256 `e90b632afae95c7f…`）；§7 补 v1.2.11 行（发布落点待填）。
  - 2026-10-29 @v1.2.11（**归版调整 + 补 §3.4**）: 修正 - 真机反馈的截图链路两个 P0（截完图进程直接消失 /
    首次截图只有半个屏幕）与两个 P1（锁屏计入时长 / 分类失败被永久缓存）**并入 v1.2.11**，不另开新版本号。
    理由：v1.2.11 从未发布（远端无该 tag），若让它先单独发出，用户装完仍会「截完图就消失」、得再升一次才好。
    同步项：头部「最后更新」推到 2026-10-29 并补第二块内容摘要；IPC **88 → 89**（新增 `take_capture_ready`）；
    §3.1「releaseBody 现值」更新为 **96 行 / 10,431 字节 × 3 份逐字节相同，SHA256 `b7fd6b0ef1dc8e7e…`**；
    §7 的 v1.2.11 行补两段 P0/P1 并改「IPC 对账 89 = 89」。
    **新增 §3.4「运行库下载完整性 + 截图事件不丢」** —— 把「落盘四条不变式」「`panic` 必须 unwind 且
    验证只能走 release 档」「`capture-ready` 不可依赖恰好收到」写成改这几个文件前必读的约束。
    ⚠️ 同期并存的「多盘枚举 + 三端磁盘口径统一」（`src-tauri/src/system_load/`，注释标 v1.2.12）
    **不并入本版**，顺延为 v1.2.12 —— 它改的是用户可见数值（磁盘占用百分比会变），与稳定性修复混发不便讲清。
  - 2026-10-30 @v1.2.12: 修正 - **三份 `releaseBody` 改写为 v1.2.12 合并口径**，消除「conf 已到 1.2.12
    而正文仍是 v1.2.11」的错位（§3.1 与头部警告同步解除）。口径决策：因 v1.2.11 从未发布，正文
    **同时覆盖 v1.2.11 + v1.2.12 两版内容**，开篇用 `>` 引子明说理由 —— 否则从 v1.2.10 升上来的用户
    看不到「截完图闪退已修」这句最该知道的话（与 v1.2.7「v1.2.3~v1.2.6 四版合并」先例一致）。
    实测各 **124 行 / 15,920 字节**，三份 SHA256 `832e52905341e23d…` 逐字节相同；
    校验走 `yaml.safe_load` 解析后逐份比对 `with.releaseBody`，并断言
    `args` / `includeUpdaterJson` / `tagName` / `releaseName` / `releaseDraft` / `release` / `prerelease`
    七个兄弟键全部还在（防「正则吞兄弟键」复发）。**IPC 总数复核为 91**（从 `generate_handler!` 重数：
    48 commands + 22 screenshot + 14 pet + 3 float_window + 3 app_update + 1 float_glass）。
  - 2026-10-29 @v1.2.12: 新增 - 桌宠整改批次 1/2 落地并按 §1.1 把版本号推到 **1.2.12**
    （tauri.conf.json / package.json / package-lock ×2 / README 徽章 + 版本历史行 /
    ARCHITECTURE 头部 + §3.1 + §5 + §9 + §11 / CHANGELOG / 本文件 §7）。
    头部「最后更新」改为 v1.2.12 并**明确标注三份 `releaseBody` 仍是 v1.2.11 文案**（§3.1 同步加警告），
    因为 conf 已到 1.2.12 而正文未改 —— 此时打 tag 会让 Release 正文漏掉整版内容，
    这正是 §3 P0 清单里「最易漏」那一项的现行实例。**IPC 89→91**（+`begin_drag` / `end_drag`），
    计数方式是**从 `generate_handler!` 重新数**（48+22+14+3+3+1），不是照文档递推。
    §7 补 v1.2.12 行（发布落点待填，本版尚未打 tag）。
  - 2026-10-26 @v1.2.10: 修正 - 头部推进至 v1.2.10（macOS 交互体验专项：浅色反色 / 高度单一源 /
    菜单栏 template 图 / 更新检测三成因 / 权限弹窗 / 材质层泄漏 + 权限中心 + conf 补 x/y）；
    按「只留当前版 + 上一版一行」压缩，v1.2.8 收成一行；§3.1「当前 releaseBody 现值」由 v1.2.8
    更新为 **v1.2.10**（82 行 / 9265 字节 × 3 份逐字节相同）；§7 版本表补 v1.2.10 行。
    ⚠️ 本版**尚未发布**，§7 行的「发布落点」待 CI 跑完后回填（第二个提交，不得移动 tag）。
  - 2026-10-26 @v1.2.8: 修正 - v1.2.8 双端发布后对账。① 头部「最后更新」推进至 v1.2.8，
    并把**累积了 8 个版本（v0.9.5 ~ v1.2.7）的「上一版」堆叠段落压回 v1.2.7 一行**——
    原头部占 46 行、越滚越长已不可读，本文件价值在「怎么发」而非「发过什么」（后者归 §7 与
    README 版本历史表）。② §3.1「当前 releaseBody 现值」由 **v1.0.0 更正为 v1.2.8**
    （此前连续 7 个版本未同步此句，属文档描述滞后而非代码问题），并补「缩进块扫描」校验法
    与正则抽取的历史失败症状。③ §7 版本表补 v1.2.8 行（材质换档 / 双层职责分离 / native_blur 分档）。
-->

> 目的：定义 **版本号从哪来、发版前改哪些地方、CI 怎么跑、出问题怎么回滚**。
> 与 README 区别：README 是用户面（去哪下载、每个版本有什么），本文件是维护者面（怎么发出去）。
> 最后更新：2026-12-01（**当前版本号 v1.2.15，已于 2026-12-01 发布**：tag 落在 `6221ca0`，发版 run
> `46610855089`（attempt 2 全绿，10 资产 + `latest.json`；attempt 1 因 NSIS 依赖 CDN 618 使 windows 失败）；
> 上一版 v1.2.14 已于 2026-11-30 发布，tag 落在 `4ad29a4`，发版 run `46386419701`；
> 再上一版 v1.2.13 发布于 2026-11-09，tag `d0c6aad`。
> v1.2.15 = macOS「输入监控」权限链路修复（探针 tap 登记进列表 + `Privacy_ListenEvent` 跳转 +
> 缺权限不再假写开关）+ 键盘统计按天选期与热力图实时闪烁 + 趋势柱图按需重绘 +
> 设置页截图卡长文案迁入 Tooltip + 纠正热力图小键盘 1/2/3 与 7/8/9 键位标错；
> 当前工作区 IPC **99**（本轮只给既有命令加返回字段，净 0；= 各文件 `#[tauri::command]` 定义数，
> 与 `generate_handler!` 注册项数一致）。
> ✅ **三份 `releaseBody` 已于 2026-12-01 改写为 v1.2.15 口径**（逐字节相同，1426 字节 / 16 行，SHA256 见 §3.1）。
> ⚠️ 下面「本版内容分两块」那段讲的是 **v1.2.11**（历史留档）；v1.2.15 的完整变更见 §7 表首行与 CHANGELOG。
> 本版内容分两块，**合一次 CI 出包**（v1.2.11 此前从未发布，远端无该 tag；若先单独发出 1.2.11，
> 用户装完仍会「截完图就消失」，得再升一次才好）。
>
> 第一块：**Windows / Linux（AppImage）终于能一键升完；macOS 修掉「辅助功能已授权却报未授权」**。
> ① **应用内自动升级（新模块 `app_update.rs`）** —— 与 `commands::check_for_update` **并存不替代**：
> 后者只告知并跳浏览器，前者真的「查 + 下 + ed25519 验签 + 装」。三平台分支互不相同：
> **Windows** 拉起 NSIS 后**进程立即退出**（upstream `install_inner` 在 `ShellExecuteW` 后直接
> `process::exit(0)`，`install()` 永不返回 → 前端那条成功 toast 永远走不到，故刻意不写）；
> **Linux 仅 AppImage** 原地覆盖并重启；**deb / rpm 明确不参与**（走 `pkexec dpkg -i` / `rpm -U`，
> 每次升级过一次系统授权框，本就该由包管理器接手），用 `bundle_type()` 识别自身包型；
> **macOS 主动关闭**两个理由：(a) ad-hoc 签名让「升级后授权失效」每次都复发，(b) `latest.json`
> 缺 macOS 条目时 updater 返 `Err(TargetsNotFound)` 而非「无更新」，会每次启动刷错误日志。
> ② **「辅助功能已授权却报未授权」（P0）三层** —— 设置页提示条件写反；「重置并重启」只清
> `ScreenCapture`（`tccutil reset` 的**服务名按服务不同且大小写敏感**）；真因是 **TCC 按进程快照**
> **× ad-hoc 签名 cdhash 每次 CI 都变**。顺带确认辅助功能**非功能必需**（空闲检测走
> `CGEventSourceSecondsSinceLastEventType`），未授权不影响计时准确性。
> ③ **updater 依赖钉 `=2.12.0`** —— 2.13.0+ 要 Rust 1.90 + edition 2024，裸写 `"2"` 会解析到
> 2.14.x 直接编不过。④ **CI 出 `latest.json`** —— 三个 `tauri-action` 一律 `includeUpdaterJson: false`
> （`uploadUpdaterJson` **不是真实输入名**，会被静默忽略致三平台互相覆盖），改由独立 `updater-json`
> job 汇总；`pub_date` 必须**严格 RFC3339**（解析错误变 `DeError` 会中断整个检查）。
> ⑤ **`.gitignore` 的 `scripts/` 会匹配任意层级**，吞掉 `.github/scripts/` —— 本地正常、CI 才报
> 文件不存在，已锚定 `/scripts/`；另加 `*.key` / `.tauri/` 保护私钥。
>
> 第二块（10-29 补入）：**截图链路的两个 P0 + 两个 P1**，来自真机反馈
> 「第一次截图只有半个屏幕，第二次才是全屏，截完图程序崩溃」。
> - **P0 截完图进程消失**：下载校验在拉不到 `.sha256` 时 `return true` 放行 + 只看 HTTP 200 不看字节数
>   → 残缺 dylib 被当成功；落盘非原子直写目标路径 → 半截文件被 `is_file()` 认定「已就绪」，
>   **此后每次启动都崩**；`ort::setup_api()` 用内建 `expect`，而 release 是 `panic = "abort"`
>   → `process::abort()`，**无 Err 出口**。修法四层见 §3.4。
> - **P0 首次截图半屏**：遮罩窗懒创建时 WebView 还在加载 SPA，`emit_to` 即发即弃而监听器未注册
>   → 事件丢弃 → `meta` 恒 null、`vw/vh` 停在 800×600 → 全选半屏、缩放比例错。
>   修法见 §3.4（新增 IPC `take_capture_ready`，**89 = 89** 已对账）。
> - **P1 锁屏计入时长**：`loginwindow` 等锁屏进程命中即结束会话并跳过本 tick（精确名匹配）。
> - **P1 分类失败被永久缓存**：改为负缓存 + 10 分钟 TTL。
>
> ⚠️ **本版 macOS 侧改动仍未经真机目视复验**：需在 Mac 上确认授权提示状态与重置按钮的实际落点，
> 以及截图遮罩在 Retina 屏上的实际观感。
> ⚠️ **首次启用前必做**：GitHub Secret `TAURI_SIGNING_PRIVATE_KEY` 未配 → CI 出包时签名步骤失败；
> 私钥 `~/.tauri/screentime-pro.key` **丢失即全体用户永久收不到更新**。
> 上一版 v1.2.10：macOS 交互体验专项（浅色反色 / 高度单一源 / 托盘 template 图 / 更新检测三成因 /
> 权限弹窗 / 材质层泄漏 + 权限中心 + conf 补 x/y），Windows / Linux 零功能改动。
---

## 1. 版本号的唯一真实来源

**`src-tauri/tauri.conf.json` 的 `version` 字段** 是唯一权威。

原因：CI 的 `.github/workflows/build.yml` 使用 `tauri-apps/tauri-action@v0`，其
`tagName: "v__VERSION__"` / `releaseName: "v__VERSION__"` 占位符由 tauri-action
**从 `tauri.conf.json` 读取**并替换。改这里 = 改 tag 名 = 改产物文件名。

```json
// src-tauri/tauri.conf.json
{
  "version": "0.8.0"   // ← 改这里，其他都是同步
}
```

### 1.1 版本同步点清单（发版前逐项 grep 核对）

| # | 位置 | 是否影响构建 | 说明 |
|---|------|--------------|------|
| 1 | `src-tauri/tauri.conf.json` → `version` | ✅ **决定 tag / 产物名** | 唯一真实来源 |
| 2 | `package.json` → `version` | ❌ 不影响 | 需与 #1 一致，否则前端 `getVersion()` 与安装包名对不上 |
| 3 | `package-lock.json` → `version`（根节点 + `packages[""].version` 两处） | ❌ | 与 package.json 保持一致 |
| 4 | `README.md` → 顶部 Version 徽章 | ❌ | 用户第一眼看到的版本号 |
| 5 | `README.md` → 版本历史表新增一行 | ❌ | 用户判断要不要升级的依据 |
| 6 | `docs/ARCHITECTURE.md` → 头部版本声明 | ❌ | 维护者面，易遗漏 |
| 7 | `CHANGELOG.md`（本地，不入库）→ 追加 | ❌ | 详细变更留底 |

一键核对（应只剩「预期版本」一种输出）：

```bash
grep -rn '"version"' src-tauri/tauri.conf.json package.json
grep -n '"version"' package-lock.json | head -3
grep -n 'badge/version' README.md
```

### 1.2 ⚠️ `src-tauri/Cargo.toml` 的 `version` **不在**同步范围内

当前 `Cargo.toml` 是 `version = "0.1.0"`，与 `tauri.conf.json` 的 `1.2.15` 长期脱节。
**这是已知且无害的**：Tauri 2 的打包版本、DMG/NSIS 文件名、Git tag 全部取自
`tauri.conf.json`，Cargo 版本号不参与。

- **不要**为了"看起来对齐"而单独改 Cargo.toml（会造成"版本号已升"的错觉）。
- 若未来确实要对齐，请在发版清单里显式加一行，并理解它**不改变任何产物行为**。

---

## 2. SemVer 策略

当前处于 `1.x.y` 阶段，采用标准 SemVer：

| 变更类型 | 版本号动作 | 示例 |
|----------|-----------|------|
| 新功能 / 较大 UI 改动 | **minor** +1，patch 归零 | 1.2.13 → 1.3.0 |
| bug 修复 / 细节优化 / 文案 | **patch** +1 | 1.2.13 → 1.2.14 |
| 破坏性变更（数据结构、IPC 契约） | **major** +1 | 1.2.13 → 2.0.0 |
| 内部自测 / 灰度 | 加预发布后缀 | `1.3.0-beta.1`、`1.3.0-36` |

规则：

- **Beta 后缀**只用于本地自测包，不进 README 正式版本历史表的「🚀 正式版」列。
- 一旦打正式版 tag，**不再复用该版本号**；发现问题就升 patch 重发（参考 v0.7.0 → v0.7.1 的修复重发）。
- 预发布包在 CI 中把 `prerelease: true`，正式版 `prerelease: false`。

---

## 3. 发布前检查清单（P0 硬性）

> 构建成功 ≠ 可发布。以下任一项未通过，**不得打 tag**。

- [ ] **本地构建通过**：`npm run build`（含 `vue-tsc --noEmit` 类型检查）+ `npm run tauri build`
- [ ] **版本号已在 §1.1 全部同步点更新**，且 `grep` 无旧版本残留
- [ ] **⚠️ `build.yml` 的 `releaseBody` 已改写为本版内容**（见 §3.1，最易漏）
- [ ] `README.md` 版本历史表已追加本版行
- [ ] 三平台功能自测通过（至少：启动采样、托盘、数据落库、导出导入）
- [ ] 无遗留调试代码 / 硬编码本地路径 / 明文凭证
- [ ] **已获得用户明确的「发布」指令**（红线：AI 不得自行 push/tag/release）

### 3.1 ⚠️ 最易漏：`releaseBody` 是硬编码死文本

`.github/workflows/build.yml` 中三个 job（windows / linux / macos）**各写了一份**
`releaseBody`，内容是**硬编码的字符串**，不会自动跟着版本变。

**当前仓库的三份 `releaseBody` 已是 v1.2.15 的文案**（v0.7.6 起每版发版时同步改写），
与 `tauri.conf.json` 的 `1.2.15` **已对齐**。三份**逐字节相同**（实测各 **1426 字节 / 16 行**，
SHA256 `dadb28e650a255bc07815367d9d9d602d6051fc1e9cfa9a4bdd94f2a31cfc78e`），线上 Release `v1.2.15` 的正文实测 536 字符（即这 1426 字节的解码长度），确认发版用的是本版文案而非上一版遗留。校验三份一致性可用「缩进块扫描」而非正则：
取 `releaseBody: |` 的基准缩进，正文缩进为基准 +2，遇到首个非空且缩进 ≤ 基准的行即视为块结束。
（历史上用正则 `releaseBody: \|\n(.*?)(?=\n      - name:)` 抽取，会吞掉后续兄弟键，
症状是三份「长度分别为 3757/3757/3758」且差异恰好落在 `release: true` vs `release: false`。）
v1.2.15 的 body 结构沿用精简口径：标题行 → 一句本版主题（macOS 监听权限死路 + 键盘渲染与查看）→
六项主要更新（探针 tap 登记进「输入监控」/ 权限中心新增行与假开关 / 提示去内部标记串 / 柱图按需重绘 /
实时闪烁与按天选期 / 小键盘键位纠正与截图卡 Tooltip）→ 一句验证（**145 项测试** + Clippy + vue-tsc + vite，
并重申键盘统计默认关闭）→ 一句实机边界（macOS 弹框与列表登记、小键盘点位、真人打字、Linux X11）。
上一版 v1.2.14 的 body 为：标题行 → 一句本版主题（键盘统计 + 趋势/规则/配色调整）→
六项主要更新（键盘统计与隐私口径 / 趋势选期 / 规则迁移 / VPN 系统代理 / 玻璃去灰实测值 / 弹窗与 Tooltip）→
一句验证（**139 项测试** + Clippy + vue-tsc + vite + Windows 实机）→ 一句实机边界（真人打字、macOS 输入监控、Linux X11），
共 16 行 / 1244 字节（SHA256 `19d778bc722d0eb91560e6d17073022047ef513efb480b10ec7f804e64c45388`）。
上一版 v1.2.13 的 body 为：标题行 → 一句本版新增网络详情与集中修复 → 三项主要更新（网络详情 / 关键修复 / 兼容性）→ 一句验证 → 一句实机边界，共 13 行 / 780 字节（SHA256 `b8bd6cc4ec31f13d25e4ab391910743c61b1c26a4a59069233f903cf0fdd1262`）。
上一版 v1.2.11 的 body 为：标题 → `> 本版两块主题`（截图两个 P0 + 应用内自动升级）→
`🔴 P0 修复一`/`二` → `✨ 新增`（自动升级）→ `🐞 修复三~五`（锁屏计时 / 分类负缓存 / 辅助功能误报）→
`🐞 关于 macOS 为何仍不自动升级`（写明是**已知边界非缺陷**）→ `📌 已知局限` → `✅ 验证`
（96 行 / 10,431 字节）。
上一版 v1.2.10 的 body 为 `🐞 修复一~六`（浅色反色 / 高度双源 / 菜单栏图标 / 更新检测三成因 /
权限弹窗 / 材质层泄漏）→ `✨ 新增`（权限中心）→ `📌 已知局限`（**明确写出 macOS 侧未经真机目视复验**）→
`✅ 验证`。更早的 v1.2.8 的 body 为 `🐞 P0 修复`（玻璃右端 3px 灰边 + 右角双弧的根因与四步修法）→
`🔍 为什么会这样`（材质按窗口矩形绘制、CSS 只覆盖内容区的机制说明）→ `✅ 验证` →
`📌 已知局限`（2423 chars / 37 行）。更早的 v1.2.7 为「累积修复版（v1.2.3 ~ v1.2.6 四版合并）」——
三类静默失效（设置页初始化竞态 / 截图遮罩窗抢前台 / OCR 行排序 panic）+ 体积 −62.6%。
更早的 v1.0.0 为两段：「#### ✨ 新功能（本版重点）」滑动截长图 + mac 画中画 + 文字标注可拖动，
「#### 🧹 工程收口」proc::hidden / cfg 收口 / IPC 88→92，末尾「#### 📊 包体积」表。
历史教训：v0.7.5 及以前长期停留在 v0.7.0 的旧文案（"整合 0.6.2 全部 Beta 修复"、
日历月视图、喂食系统修复等），与当版内容完全无关。
**v1.2.8 发版时另发现一处长期偏差**：`releaseBody` 现值说明上一版还写着「v1.0.0 的文案」，
实际早已随 v1.2.0 / v1.2.1 / v1.2.2 / v1.2.7 改写——**说明性文字比代码更容易滞后**，
本节点的核对应与 `grep -c 'releaseBody' build.yml` 一起做，不能只看文档描述。


> 后果：若打新版 tag 却忘了改这里，线上 Release Notes 会显示**上一版**的内容，
> 用户看到的更新说明完全错误。

**发版前必须**：把三处 `releaseBody` 全部替换为 §5 的 NOTES 模板内容。建议三份保持一致
（Linux 那份可以精简，但关键修复项不能少）。

### 3.2 CI 行为要点（与直觉不同，务必记住）

| 现象 | 真相 |
|------|------|
| macOS job 里 `release: false` | Release 由 **Windows / Linux** job 创建；macOS job 先注入门禁修复脚本，再用 `gh release upload --clobber` 覆盖上传 DMG |
| macOS job 会等待 Release 就绪 | 轮询 `gh release view`，最多等 30 × 10s ≈ 5 分钟，超时则该步失败（DMG 不会更新） |
| 产物文件名 | `ScreenTime.Pro_{ver}_aarch64.dmg` / `ScreenTime.Pro_{ver}_x64-setup.exe` / `ScreenTime.Pro_{ver}_amd64.AppImage` / `ScreenTime.Pro_{ver}_amd64.deb` / `ScreenTime.Pro-{ver}-1.x86_64.rpm` |
| DMG 内被额外注入了文件 | `修复门禁.command` + `首次打开必读.txt`（无 Apple 公证，靠 `xattr -dr com.apple.quarantine` 绕过 Gatekeeper） |
| 触发方式 | push `v*` tag，或 `workflow_dispatch` 手动触发 |

### 3.3 🔑 `latest.json` 与自动升级（v1.2.11 起，发版必查）

自动升级走 Tauri 官方 updater，**客户端硬编码公钥**（`tauri.conf.json` 的
`plugins.updater.pubkey`，值是**公钥内容本身**而非文件路径），只认用对应私钥签过的包。

**三条硬约束（任一条不满足 = 全体用户收不到更新，且不会有任何报错提示）：**

1. **`TAURI_SIGNING_PRIVATE_KEY` 必须已配进 GitHub Secrets**，且
   `bundle.createUpdaterArtifacts: true` 已在 `tauri.conf.json` 里。
   私钥文件（默认 `~/.tauri/screentime-pro.key`）**丢失即无法补救** —— 已安装的客户端只认
  这把钥匙签的包，只能让用户手动重装。**该文件不入库、不进 CI、不写进任何文档。**
2. **`latest.json` 必须由 CI 的 `updater-json` job 统一生成**。三个 `tauri-action` 步骤都写了
   `includeUpdaterJson: false` —— 因为每个平台 job 各自生成会**互相覆盖**（后传的赢），
  最终线上只剩最后跑完那个平台的条目。
   ⚠️ 该输入名是 **`includeUpdaterJson`**；曾经想用的 `uploadUpdaterJson` **不存在**，
   Actions 对未知输入只 warning 不报错 —— 写错了本地完全看不出来。
3. **`pub_date` 必须是严格 RFC3339（UTC，`Z` 结尾）**。updater 用
   `OffsetDateTime::parse(..., Rfc3339)`，解析错误被转成 `DeError` 后**中断整个检查流程**
   （不是跳过该平台），所以一个坏时间戳能让全平台更新失效。
   生成方式是 `date -u +%Y-%m-%dT%H:%M:%SZ`，脚本里还有正则守卫；
   **不要**用 `github.event.repository.updated_at`（格式不是严格 RFC3339）。

**平台覆盖范围（本版刻意如此，不是缺陷）：**

| 平台 / 包型 | 应用内升级 | 说明 |
|---|---|---|
| Windows NSIS / MSI | ✅ | 拉起安装器后**进程会退出**（upstream 在 `ShellExecuteW` 后 `process::exit(0)`） |
| Linux AppImage | ✅ | 原地覆盖自身 + `app.restart()` |
| Linux deb | ❌ | 走 `pkexec dpkg -i`，每次都要系统授权框 → 交给 `apt upgrade` |
| Linux rpm | ❌ | 走 `rpm -U`，同上 → 交给 `dnf upgrade` |
| macOS | ❌ | ad-hoc 签名使授权每次升级都失效；且缺条目时返 `TargetsNotFound` 而非「无更新」 |

`latest.json` 因此只含两个平台键：`windows-x86_64-nsis`、`linux-x86_64-appimage`
（Linux job 若同时产出 deb/rpm，脚本按 glob 精确匹配裸 `*_amd64.AppImage`，签名取同路径 `.AppImage.sig`）。

**Gitee 侧手工步骤**：`plugins.updater.endpoints` 配了 GitHub 与 Gitee 两个地址，但 CI 只上传
GitHub。Gitee 的 `latest` Release 需**手工上传同名 `latest.json`**，否则 Gitee 渠道的客户端
会在第一个 endpoint 失败后回落到一个 404 地址。

**发版后验收**（v1.2.11 起每版都做）：
```bash
curl -sL https://github.com/Slk90s/screentime-pro/releases/latest/download/latest.json | head -30
# 应看到 version / pub_date（严格 RFC3339）/ platforms 两个键 / 每个键有 signature（非空）
```
再用**上一版**的真实安装包点「立即升级」跑一遍端到端 —— 这是唯一能证明签名链、
下载源、安装器三者都对的方法。

### 3.4 🔴 运行库下载完整性 + 截图事件不丢（v1.2.11 起，改这两块前必读）

这两条都来自 2026-10-28 的真机崩溃（macOS 15，v1.2.10），**根因互相独立**，但都会让
「基础功能」直接不可用。改 `screenshot/ocr_engine.rs`、`screenshot/ocr_onnx.rs`、
`screenshot/mod.rs`、`CaptureOverlay.vue` 之前先读这一节。

#### (a) 运行库落盘的四条不变式（`ocr_engine.rs`）

背景：macOS / Linux 的增强取字运行库**不随包**，运行时从 `ocr-runtime` Release 下载
（见 §5.1）。旧实现对此毫无防护，于是「下载被中途切断」= 「一份残缺 dylib 被当成成功」=
「`ort` 内部 `expect` 失败」= 「`panic = "abort"` 下 `process::abort()`」= **进程直接消失**。

现行实现必须同时满足四条，缺一条就会退回旧行为：

1. **先写 `.tmp`，校验通过才 `rename`**。不变式：**目标路径要么不存在，要么是一份通过校验的
   完整文件**。直接 `fs::write(target)` 会在中途失败时留下半截文件，而半截文件会被
   `resolve_ort_lib` 的 `is_file()` 认定为「已就绪」→ **此后每次启动都崩**。
2. **体积闸门 `RUNTIME_MIN_BYTES`（8 MiB）**。真实运行库是 29~42 MB，任何 MB 级以下的文件都是坏的。
   ⚠️ 这个值同时是**上界约束**：Windows 随包的 `onnxruntime.dll` 是当前最小的真实 lib
   （18,446,136 字节），而 Windows **没有下载通道**，所以下限必须显著小于它。
   单测 `runtime_size_floor_leaves_headroom_for_bundled_dll` 就守这条 ——
   初版写 10 MB 时被这个测试当场抓出余量不足（1.76×），已改 8 MB。
3. **摘要三态，不是布尔**。`verify_sha256` 返回 `Option<bool>`：`Some(true)` 匹配、
   `Some(false)` **必须拒绝**、`None` 表示拿不到 `.sha256`（只允许此时靠体积闸门放行）。
   旧的 `-> bool` 把「拿不到摘要」和「摘要不匹配」都折成 `true`，等于校验形同虚设。
4. **回读长度复核后再 `rename`**。写盘返回成功不等于字节都落了，长度不符即删 `.tmp` 并报错。

另：`looks_like_ort_lib()` 是**加载前体检**（体积 + 平台魔数 PE/Mach-O/ELF + 真 `dlopen` 后调
`OrtGetApiBase` / `GetApi(ORT_API_VERSION)`），结果按 `(路径, 长度, mtime)` 缓存 ——
否则每张截图都要重复映射几十 MB 动态库。`resolve_ort_lib` 走它，**已损坏的存量缓存会被删除**，
这是让 v1.2.10 已写入坏文件的用户自动走出坑的唯一手段（否则他们升级后照崩）。

⚠️ **`ensure_env` 失败时绝不能写 `ENV_READY`**：`ort::init_from` 只检查符号与版本，
`commit()` 完全不碰 ort api —— 所以「初始化通过」在旧实现里本身就是假信号，
真正的炸点在**之后任意一次** `Session::builder()`。

#### (b) 进程必须能兜住第三方库的 panic

`[profile.release]` 的 `panic` **必须是 `"unwind"`**，且 `ocr_onnx.rs` 的 `guard_ort_panic`
必须包住 `warmup` / `recognize_cached` 两个 ort 入口。

- 原因：`ort` 的 `setup_api()` 对 `OrtGetApiBase` 缺失 / `GetApi` 返回 null 用的是**内建
  `expect(...)`**，我们无法把它改成 `Result`。`abort` 之下 panic 绕过栈展开直接
  `std::process::abort()`，用户只看到「闪退」，没有任何日志之外的线索。
- **验证方式（别搞错）**：dev 档默认就是 unwind，所以「dev 下测试通过」**不能证明**线上配置。
  必须跑 `cargo test --release --lib screenshot::ocr_onnx::tests::ort_panic`
  （`lto = true` + `codegen-units = 1` 会全量重编，约 14 分钟）。结果应是 `1 passed`。
- 若有人把 `panic` 改回 `abort`，该测试会让 **test binary 硬崩**（不是 FAILED，是进程消失）——
  这正是期望的报警方式，不要把它改成「更友好」的断言。
- `strip` 用 `"debuginfo"` 而非 `true`：panic 消息串在 `.rodata`，`strip = true` 删不掉文字
  但会连行号一起去掉，线上只剩函数名。

#### (c) `capture-ready` 事件不可依赖「恰好收到」（`mod.rs` + `CaptureOverlay.vue`）

遮罩窗是 `visible(false)` **懒创建**的。首次截图时 WebView 正在从头加载整个 SPA，
而 Rust 的 `emit_to` **即发即弃** —— 监听器要等 `onMounted` 里 `await listen(...)` 才注册，
事件在无人接收时被丢弃。后果不是「没截到」，而是**静默算错**：`meta` 恒为 `null`、
`vw/vh` 停在窗口创建默认值（800×600）→ `selectAll()` 只有半屏、`k = physical_width / vw`
算出错误比例、导出图尺寸跟着错。第二次截图窗口已存在，于是「恢复正常」—— 极难复现定位。

两条约束：

1. **载荷必须同时进状态槽和事件**。`ScreenshotState.pending_capture` 存一份，
   新增命令 `take_capture_ready`（`.take()`，取走即清空）。事件仍发，但前端不得依赖它。
2. **前端必须在监听注册完成后主动拉一次兜底**，且两条入口都收敛到 `startSession`
   （`sessionStarted` 去重），再配 `sessionGeneration` 代际守卫 —— 用户按 Esc 取消后，
   上一轮的异步结果不能把画面写回去（每个 `await` 之后都要复查代号）。

几何基准：`cw`/`ch` 由**载荷的 `width`/`height`** 派生，`k` 优先用载荷的 `scale_factor`。
`vw`/`vh` 只作为 `sync()` 与兜底存在，**选区、`clampBox`、工具条定位不得再用它** ——
窗口何时重排都不该影响选区与导出尺寸。

> IPC 计数：本版新增 `take_capture_ready`，总数 **89**（88 → 89）。
> 改命令后务必实地数（`generate_handler!` 注册项数与 `#[tauri::command]` 函数数双向比对，
> 两者相等才算数），不要凭文档递推 —— 见 §9 的权威脚本。

---

## 4. 发布步骤

```bash
# ① 改版本号（唯一真实来源）
#    src-tauri/tauri.conf.json → version: "0.8.0"
#    同步 package.json / package-lock.json / README 徽章 / README 版本历史表 / ARCHITECTURE 头部

# ② 改写 build.yml 三处 releaseBody（§3.1，最容易漏）

# ③ 本地构建验证
npm run build
npm run tauri build

# ④ 提交
git add -A
git commit -m "release: v0.8.0"

# ⑤ 打 tag 并推送（这一步会触发 CI 三平台构建）
git tag v0.8.0
git push origin main
git push origin v0.8.0

# ⑥ 观察 CI：https://github.com/Slk90s/screentime-pro/actions
#    三平台全绿后，核对 Release 页面的 Notes 与产物
```

> 快捷脚本见 §6，可存为本地 `scripts/release.sh`（`scripts/` 已被 .gitignore 排除，不入库）。

### 4.1 重切同名版本（已发布的版本修完 P0 后重发同版本号）

用在「版本**已发布**、但随后发现该版有 P0、且该版几乎没有真实下载」的场合（v0.9.0 即为首例）。
**不升版本号**，直接删掉旧的 tag / Release 后重切：好处是用户不必理解两个版本号，
代价是同一版本号存在过两份二进制 —— **必须在 CHANGELOG 与 Release 正文里讲明**。

```bash
# ① 代码与文档改完，先跑完 §3 全部检查（P0 硬性）。版本号不用动。

# ② 推 main（build.yml 有改动时 PAT 会被拒 → 一律走 SSH over 443）
git push git@github.com:Slk90s/screentime-pro.git refs/heads/main:refs/heads/main

# ③ ⚠️ 先删 Release，再删 tag —— 顺序反了会留下指向空 tag 的 Release
TOKEN=$(gh auth token)
#    release_id 取：GET https://api.github.com/repos/Slk90s/screentime-pro/releases/tags/vX.Y.Z
curl -s -X DELETE -H "Authorization: token $TOKEN" \
  "https://api.github.com/repos/Slk90s/screentime-pro/releases/<release_id>"
git push git@github.com:Slk90s/screentime-pro.git :refs/tags/vX.Y.Z

# ④ 本地重打 tag 指向新提交并重推（触发 CI 三平台）
git tag -f vX.Y.Z <新 sha>
git push git@github.com:Slk90s/screentime-pro.git refs/tags/vX.Y.Z:refs/tags/vX.Y.Z

# ⑤ 盯 CI；出包后核对 target_commitish == 新 sha、6 资产 size
curl -s -H "Authorization: token $TOKEN" \
  "https://api.github.com/repos/Slk90s/screentime-pro/releases/tags/vX.Y.Z" \
  | python -c "import sys,json;d=json.load(sys.stdin);print(d['target_commitish']);[print(a['name'],a['size']) for a in d['assets']]"

# ⑥ Gitee 侧同法重建：先删 Release 再删 tag → 重推 tag → 重建 Release → 重传资产
```

- ✅ **只重推 tag 而不删 Release 是可行的**（v0.9.0 重切实测）：Release 已存在时，CI 的
  release 步骤走的是**「找到既存 Release → 上传资产」**路径（日志先打
  `Found release with tag vX.Y.Z.` 再 `Uploading ...`），三次运行均成功。
  真正会失败的是**反向情形**：Release 不存在时 CI 会去 **create**，而它拿到的
  `GITHUB_TOKEN` 建 Release 会 **403**（详见 §4.2）。
- ⚠️ **Gitee 侧删 Release 会释放附件配额**，重传后总量不变，无需额外腾空间；但重建后要复核
  `assets` 数 = 上传数 + 2（自动源码包）与逐文件字节数。
- 记录要求：CHANGELOG 写清「首发版有什么问题 + 重切后指向哪个 commit」；
  README 本版行标注「本版为重切版」；**三份 `releaseBody` 也要在标题下补一行重切提示**。

### 4.2 ⚠️ CI 建 Release 会 403 —— 必须"先建 Release，再让 CI 上传"

v0.9.0 重切时踩到（run `35313764939`）：CI 三平台都**构建成功**，但都在
`Build Tauri (*)` 这一步的最后倒下：

```
Couldn't find release with tag v0.9.0. Creating one.
##[error]Resource not accessible by integration -
         https://docs.github.com/rest/releases/releases#create-a-release
```

排查结论与操作约定：

- **不是代码/构建问题**，是 `GITHUB_TOKEN` 调 `POST /releases` 被拒。当时 workflow 里
  **已显式写了 `permissions: contents: write`**，仓库 `default_workflow_permissions`
  也已改成 `write`，仍然 403 → **不要再指望靠改权限让它能建 Release**。
- 同一 token **上传资产是正常的**（`Uploading ...` 无报错）→ 说明写权限本身在，
  只是 create 那一步过不去。因此**绕过方式**：发版前用 **PAT** 先把 Release 建好，
  CI 就只走上传路径。
- ⚠️ **权限在 workflow run 创建时冻结**：改完权限设置后 **rerun 同一个 run 无效**
  （run_attempt=2 仍报同样 403），必须产生**全新 run**。
- ✅ 顺手的技巧：用 `POST /releases`（PAT）+ `target_commitish=<sha>` 建**已发布** Release 时，
  GitHub 会在该 commit **自动创建 tag**，并**触发 tag push 的 workflow run** ——
  省掉一步 `git push` tag。v0.9.0 重切版就是这么发起的（run `35316034016`，三平台全绿）。
- 🔴 **绝对不要拿 `POST /releases` 去"探测"一个已有 Release 的 tag**：实测会把**已发布**的
  版本变成**草稿**（当时 v0.8.2 被这样转成草稿，出现两个同 tag 记录；删掉草稿那一条即恢复
  发布态）。要查已有 Release 请用 `GET /releases/tags/<tag>`。

---

## 5. NOTES 模板（填进 `releaseBody` / Release 页面）

```markdown
### 屏幕时间管家 ScreenTime Pro vX.Y.Z — 本次更新

**✨ 新功能**
- 

**🐛 修复**
- 

**⚠️ 已知问题**
- 

**📦 下载**
| 平台 | 文件 |
|------|------|
| macOS (Apple Silicon) | `ScreenTime.Pro_X.Y.Z_aarch64.dmg` |
| Windows (x64) | `ScreenTime.Pro_X.Y.Z_x64-setup.exe` |
| Linux (x64) | `ScreenTime.Pro_X.Y.Z_amd64.AppImage` / `ScreenTime.Pro_X.Y.Z_amd64.deb` |

> macOS 首次打开若提示「已损坏」，请先拖入「应用程序」，再右键打开 DMG 内的
> 「修复门禁.command」。完整版本历史见仓库 README。
```

---

## 6. 一键发布脚本（本地用，不入库）

```bash
#!/usr/bin/env bash
# scripts/release.sh — 交互式发版：改版本 → 校验 → 提交 → 打 tag
# 用法：bash scripts/release.sh 0.7.6
# 注意：脚本**不会**自动 push，最后一步需人工确认（红线：AI 不得自行发布）
set -euo pipefail

NEW="${1:-}"
[[ -z "$NEW" ]] && { echo "用法: bash scripts/release.sh <version>  例: 0.7.6"; exit 1; }

CONF="src-tauri/tauri.conf.json"
PKG="package.json"

echo "==> 写入版本 $NEW"
sed -i.bak "s/\"version\": \".*\"/\"version\": \"$NEW\"/" "$PKG" && rm -f "$PKG.bak"
# tauri.conf.json 的 version 通常是文件中第一个 "version"
python3 - "$CONF" "$NEW" <<'PY'
import json,sys,re
p,v=sys.argv[1],sys.argv[2]
s=open(p,encoding='utf-8').read()
s=re.sub(r'("version"\s*:\s*)"[^"]*"', lambda m: m.group(1)+'"%s"'%v, s, count=1)
open(p,'w',encoding='utf-8').write(s)
PY

echo "==> 校验同步点"
grep -n '"version"' "$CONF" | head -1
grep -n '"version"' "$PKG"  | head -1

echo "==> 构建（类型检查 + 打包）"
npm run build
npm run tauri build

echo
echo "⚠️  发布前请确认已完成："
echo "   1. build.yml 三处 releaseBody 已改为本版内容"
echo "   2. README 版本历史表已追加"
echo "   3. 三平台自测通过"
echo
read -r -p "确认提交并打 tag v$NEW ? [y/N] " ok
[[ "$ok" != "y" ]] && { echo "已取消"; exit 0; }

git add -A
git commit -m "release: v$NEW"
git tag "v$NEW"
echo "已本地提交并打 tag。请人工执行："
echo "   git push origin main && git push origin v$NEW"
```

---

## 7. 版本历史

> 用户面完整说明见 `README.md` 版本历史表（含每版亮点）。下表为发布状态留底。

| 版本 | 发布时间 | 状态 | 关键说明 |
|------|----------|------|----------|
| **v1.2.15** | 2026-12-01 | ✅ **已发布** · 🔴 **macOS 输入监控权限链路 + 键盘按天与实时闪烁 + 柱图按需重绘** | **macOS 权限（真机反馈的根因）**：`CGRequestListenEventAccess` 每个安装只弹一次框，被拒后既不再弹、也不把应用写进「输入监控」列表 —— 真正登记列表的是**创建 tap 这个动作**，故新增 listen-only 探针 tap（建好即释放）；配套补 `input_monitoring` 权限位、`Privacy_ListenEvent` 跳转锚点、`tccutil reset ListenEvent`（服务名不是 `Keyboard`），IPC 不再泄漏 `permission_required:` 内部标记串，**缺权限时不再写开关**（此前是显示已开启但一条没采）。**键盘**：`period="day"` 支持选定某天（当天取 00:00→now、历史取整日、未来直接报错）；热力图按进程内 `last_key_seq` **序号变化**闪烁（内存态、不入库、重启清零）；柱图改「序列签名 + 逐点数值」双比对，没敲键一次都不画、只有数值变才 `update("none")`。**文案**：设置页截图卡 7 处长说明迁入 Tooltip，与状态栏卡同规格。**纠正**：v1.2.14 热力图小键盘 1/2/3 与 7/8/9 两行 usage id 写反（HID 递增 0x59=1…0x61=9，`input/macos.rs`、`input/linux.rs` 两张映射表一致）。**工程**：新增 `src/utils/keyLabel.ts` 统一热力图/Top 榜/柱图三处键位命名；**IPC 仍 99**、无 DDL 变更；i18n zh/en 各 606 对齐。**验证**：**145 passed / 0 failed / 10 ignored**、Clippy `-D warnings` 零警告、fmt、vue-tsc、vite build。**边界**：macOS 弹框与列表登记、`Privacy_ListenEvent` 跳转、小键盘点位、真人打字节奏、Linux X11 均需实机；macOS 编译由 CI 验（本机交叉编译缺 `cc`）。**发布落点**：tag `v1.2.15` → `6221ca0`，发版 run `46610855089`（attempt 1 的 windows 作业因 NSIS 插件 CDN 618 失败，重跑 attempt 2 四作业全绿）；Release **10 资产**：`latest.json` 1378、`ScreenTime.Pro_1.2.15_x64-setup.exe` 23,870,012（+sig 428）、`_aarch64.dmg` 21,860,036、`_amd64.AppImage` 105,833,664（+sig 428）、`_amd64.deb` 21,674,568、`-1.x86_64.rpm` 21,674,219、`_aarch64.app.tar.gz` 21,001,125（+sig 416）。`latest.json`：version 1.2.15、`pub_date` 严格 RFC3339、只有 `windows-x86_64-nsis` 与 `linux-x86_64-appimage` 两键且签名非空（macOS 不参与自动升级是既有决策）。DMG 注入已验（CI 日志 `Injected 修复门禁.command + 首次打开必读.txt into DMG` → `Re-uploaded injected DMG to Release v1.2.15`）。旧 Release 未被动过：v1.2.14 仍 10 资产、v1.2.13 仍 9。gitee 远端本轮未推。 |
| **v1.2.14** | 2026-11-30 | ✅ **已发布** · ✨ **键盘输入统计 + 趋势按周/月选期 + 规则迁入设置 + 玻璃去灰** | **键盘统计**：三端物理按键次数（Win `WH_KEYBOARD_LL` / macOS 只读 `CGEventTap` / Linux X11 `XRecord`），HID usage id 作键位标识，`key_usage_daily` 按设备+日+键聚合，默认关闭、不落文字与顺序；查询前 flush，UI 1s 轮询。**趋势/规则**：日历锚点按周/月选期、条形图随区间重算；规则迁入设置页独立子视图，搜索分页走后端。**视觉**：Windows 玻璃只改色相不动 0.48 压暗（彩度 14.9→42.3、对比度 2.81→3.19，hover 0.42 候选实测 2.65 已弃用）；截图弹窗去实心色块；设置长文案进 Tooltip。**审计**：IPC 实测 94→99 并同步两侧文档；`schema.sql` 恢复权威 DDL。**验证**：139 passed / Clippy 零警告 / fmt / vue-tsc / vite build；Windows 实机复测配色与刷新链路。**边界**：真人打字、macOS Input Monitoring、Linux X11 未实体机验收 |
| **v1.2.13** | 2026-11-09 | ✅ **已发布** · ✨🐞 **拖拽/截图/设置稳定性 + SQLite 状态 + 多盘 + 工程清零** | **拖拽与窗口**：三端统一 Rust 全局光标循环，修复快甩掉队、松手回跳、跨 DPI 落点、旧会话误收尾、菜单加速、悬浮条起点保存与反复离屏；启动恢复与离屏回落已实测。**状态与指标**：`pet/state.rs` 单键 JSON 持久化 + 幂等迁移，导出/导入包含 `pet_state`；多盘支持系统盘/全部汇总/指定挂载点；辅助窗口只保留 conf 声明。**截图与设置**：提交失败保留现场、图片/OCR 会话守卫、文字颜色字号、历史多选、配置基线失败禁写。**macOS**：活动显示器枚举覆盖主副屏全屏。**网络**：三端硬件接口优先、无硬件时虚拟兜底，按接口独立差分，避免 VPN 重复计数与接口变化虚假尖峰。**工程**：删除 3 个无消费 IPC，新增松手检测与状态读写，当前 IPC 94；Clippy 零警告、头注补齐。**追加修复**：导出/备份死锁、Linux 前台与空闲采集、锁屏/无前台计时、macOS CFArray 泄漏、截图重复/跨会话提交、悬浮条启动显隐、设置与页面异步竞态。**网络详情**：悬浮条可展开链路、介质、2.4G/5G/6G、VPN 与 HTTPS p50/p95、抖动、失败率，双端点单飞且默认关闭。**二次审计回归**：规则编辑、截图 begin/commit/cancel 生命周期、玻璃显隐与隐藏探测、网络读失败基准、Linux 路由、pet_state 导入、短会话与拖拽竞态全部修复。**验证**：Rust **111 passed / 0 failed / 8 ignored**、Clippy 零警告、前端类型检查与构建通过；Windows 独立开发版完成真实拖拽/离屏/松手/多盘验收，macOS 显示器枚举与 Linux 按键查询探针通过；本次 macOS/Linux 网络模块独立 Clippy 交叉检查零警告；浏览器完成顶层弹窗、规则 mock、设置失败回滚与悬浮条慢轮询实测。**发版前仍需**：混合 DPI 双屏、macOS/Linux 实机、GitHub CI 三平台与 DMG 重传验证。**发布落点**：⏳ 待提交与 CI 授权确认后回填。 |
| **v1.2.12** | 2026-10-29 | ✅ **已发布** · 🐞✨ **桌宠整改批次 1/2（拖拽跟手 + 启动恢复 + 离屏防丢）+ 磁盘占用口径三端统一** | 两块主题：**① 桌宠整改**（`REMEDIATION-PLAN-2026-10-29.md` 批次 1 止血 + 批次 2 拖拽流畅性重构，Ryan 定「桌宠单开 v1.2.12」）；**② v1.2.11 归版时顺延的多盘 / 口径统一**。① **原生拖拽此前从未生效（整改 1.1，全案最高性价比的一行）**：`capabilities/pet.json` 缺 `core:window:allow-start-dragging`（依据 `gen/schemas/acl-manifests.json`：`core:window:default` 全 28 项不含它；对照组 `float.json` 一直有，故悬浮条原生拖拽可用），前端 `startDragging()` 被 ACL 拒 → catch → 每帧 `invoke('move_pet_window')`。**v0.6.2-beta.28 的「拖拽卡顿已根治」修的是这条回退路径，入口一直是死的**。② **macOS 改 Rust 侧拖拽循环（批次 2，新模块 `pet/drag.rs`）**：不上 mac 原生的依据是读 tao 0.35.3 —— mac 的 `start_dragging` 合成假 `LeftMouseDown`（`NSEventSubtype::WindowExposed`、pressure 硬编码 1.0）再调 `performWindowDragWithEvent:`，对无边框透明窗不稳定且**异步返回**（Promise 在拖拽刚开始就 resolve → 前端过早读位置收尾）。新 IPC **`begin_drag{grabDx,grabDy}` / `end_drag`**：按下只记抓取偏移，8ms 循环读**全局光标**自己搬窗（两轴位移都 <4px 不发），松手回传最终逻辑位置。同时解掉旧手动路径的结构缺陷（**没有 `setPointerCapture`、监听挂在 `window`** → 光标甩出宠物矩形就掉队回跳；本轮把 `setPointerCapture` 补回，但主路径已不依赖它）。**`DragMode` 四态**：`native`（Win/Linux）→ 抛错降 `rust` → 再兜底 `manual`（在途串行化，同一时刻只允许一个 `move_pet_window` 在飞）。**IPC 89→91**（48 commands + 22 screenshot + 14 pet〔窗口菜单 9 + 命中 3 + 拖拽 2〕+ 3 float + 3 app_update + 1 float_glass；⚠️ 是**重新数**的，不是照文档递推）。③ **线程约束（源码核实）**：tauri-runtime-wry 2.11.4 `send_user_message`（:235-255）主线程内联执行、否则 `proxy.send_event` fire-and-forget，`SetPosition → set_outer_position`（:3543）在主线程落地 ⇒ **不需要** `run_on_main_thread`；而 `getter!/window_getter!`（:197-211）一律「发事件 + `rx.recv()` 阻塞」⇒ **循环内零窗口 getter**，`end_drag` 回传循环自记目标值而非 `outer_position()`（`set_position` 异步，刚投的几帧还没落到 NSWindow，问到的是历史值 → 写进持久化就是「拖完回跳」）。④ **离屏校验公共 util（整改 1.3，新 `window_bounds.rs`）**：float 与 pet 共用，判据是**两轴各 ≥1/3 重叠**（旧 float 实现只有 `overlap_x`，纵向甩出屏外一路放行）；`move_pet_window` 新增 `clamp` 且**默认 false**（拖拽每帧纠偏会让窗口在用户手里弹跳）。⚠️ 纠偏后的位置**没有回写持久化**（批次 4.1 债：pet 状态只在 localStorage，Rust 读不到）。⑤ **启动恢复桌宠（整改 1.2，⚠️ 与方案字面有偏差）**：方案原写「setup 读持久化 enabled」，实际做不到（pet 开关与坐标只存 localStorage `screentime-pet`）→ 改**前端驱动**：pet 窗 `onMounted` 末尾 `restorePetOnStartup()`，顺序刻意是 `setSize → move{clamp:true} → show`（反了会以 140×140 露出一帧再撑成皮肤尺寸；纠偏也要按最终尺寸算）；`Settings.vue` 的开关 / 「显示桌宠」同步改成先 move 再 show。修前症状：设置里显示「开」但重启后宠物不出现，要关一次再开一次。⑥ **Linux X 连接缓存（整改 1.4）**：`cursor_logical` 的 linux 分支旧写法每次 `x11rb::connect(None)` 新建 socket（穿透轮询 ~18Hz，拖拽循环再叠一条 125Hz）→ 改 `thread_local!` + `Arc<RustConnection>`、读失败弃缓存自愈。🔴 **探针抓到的真实编译错误**：首版写 `conn.clone()`，而 **`RustConnection`（x11rb 0.13.2）没有实现 `Clone`** → E0599。这段 cfg 门控代码 Windows 本机 `cargo check` 不参与编译，整包 `--target x86_64-unknown-linux-gnu` 又必然**假失败**（libdbus-sys build.rs 要交叉 pkg-config，LINUX_EXIT=101 落在依赖里）→ 只能靠 `.tmp-probe-linux-cursor` 探针：正证 exit 0，反证注入 `conn.clone()` → 101。<br>⚠️ **反证本身差点是假的**：两次注入「反例」却仍 exit 0，根因是本机 `python` 是 **Microsoft Store 占位程序**（静默 no-op，脚本从没改到文件）；另一次是 **cargo 的 mtime 指纹在同秒内改文件会误判 fresh**，日志里没有 `Checking` 行就等于没重编。⑦ **磁盘口径三端统一（v1.2.11 顺延项）**：`used = total - available_to_user`；此前 Windows 用 `GetDiskFreeSpaceExW` 第 3 出参（未扣配额）、macOS 用 `f_bfree`（含 root 保留块）、Linux 用 `f_bavail`（对），后果是同一块默认 5% root reserved 的 ext4 在 Linux 上显示更满 —— **这是用户可见数值变化**，也是它不并入稳定性版 v1.2.11 的原因。多盘链（`DiskVolume` + 三端 `ffi_read_disks`，macOS 用 `getfsstat` + 类型/挂载点/只读位三重过滤避开 APFS 同容器子卷）**前端消费方未接**，带 `#[allow(dead_code)]`，**接入时必须移除**。 **验证**：`cargo test --lib` **61 passed / 0 failed / 5 ignored**（本批次 +10：`window_bounds` 7 例、`pet/drag` 3 例）/ `vue-tsc --noEmit` 零错误 / Linux 探针正证+反证。`cargo fmt -- --check` **干净**（本轮 fmt 只重写了 `pet/drag.rs`、`window_bounds.rs` 两个新文件 —— 批次 0 已把其余文件刷成 fmt-clean，**零附带改动**）。`cargo clippy --lib -- -D warnings` **62 条 = 批次 0 基线逐条相等，本批次新增 0**（两个新文件命中 0；`drag.rs` 首版自带的 3 条已修：两处 doc 列表缩进 + 一处 `if let Some(x) = f().ok()` 冗余匹配）。🔴 **真机验收全部未做，发版前必做**：Windows 拖桌宠后日志 grep `原生拖拽不可用` **0 命中**；杀进程重启后按上次位置出现；持久化坐标手改 `(-5000,-5000)` 重启应落回可见区；macOS 三条用例（横甩 400px 且光标一度离开宠物矩形 / `scripts/cdp.py` 量帧延迟与丢帧 / 拖拽中光标出体后穿透态正确）。**发布落点**：tag `v1.2.12`（commit `25489c3e0be1b978946efe4207681a5025981db6`），GitHub Release 已发布 |
| **v1.2.11** | 2026-10-29 | ✨+🐞🔴 **应用内自动升级（Windows / Linux AppImage）+ 截图链路两个 P0 修复 + macOS 授权误报三修复** | **本版两块主题合一次出包**：① 应用内自动升级；② 真机反馈的截图链路两个 P0（截完图进程直接消失 / 第一次截图只有半个屏幕）。**合成一版的原因**：v1.2.11 此前从未发布（远端无该 tag），若先单独发出 1.2.11，用户装完仍会「截完图就消失」、得再升一次才好。① **应用内自动升级（新模块 `app_update.rs`，与既有 `commands::check_for_update` 并存不替代）**：后者只「告知并跳浏览器」，前者真的「查 + 下 + **ed25519 验签** + 装」。三平台分支**互不相同**：**Windows**（NSIS / MSI）拉起安装包后**进程立即退出** —— upstream `install_inner` 在 `ShellExecuteW` 之后直接 `std::process::exit(0)`（updater.rs:876），`install()` **永不返回**，故前端刻意**不写**「安装完成」toast（那条路径在 Windows 上永远走不到）；这不是崩溃，是安装器接管。**Linux 仅 AppImage**：原地覆盖自身并 `app.restart()`。**deb / rpm 明确不参与** —— 它们走 `pkexec dpkg -i` / `rpm -U`，每次升级都要过一次系统授权框，本就该由包管理器接手（`apt upgrade` / `dnf upgrade`）；用 `bundle_type()`（`__TAURI_BUNDLE_TYPE` 二进制补丁的静态值，**dev 下返回 `None`**）识别自身包型，deb/rpm 用户点「检查更新」仍只看到「前往下载」。**macOS 主动关闭**，两个独立理由：(a) ad-hoc 签名让「升级后授权失效」每次都复发，自动升级等于把这个坑自动化；(b) `latest.json` 缺 macOS 条目时 updater 返的是 `Err(TargetsNotFound)` 而非「无更新」（`get_urls` 在 `should_update` **之前**执行，故任何版本比较都会先炸），会让用户每次启动都刷一条错误日志。并发用 **RAII 闸门**（`BUSY.compare_exchange` + `Drop` 复位），下载进度走 `tauri::ipc::Channel<DownloadProgress>`。**IPC 85→89**（自动升级 85→88；截图链路再 +1 新增 `take_capture_ready`）。② **「辅助功能已授权却报未授权」（P0）三层叠加**：**(a)** 设置页提示条件写反；**(b)** 「重置并重启」只清 `ScreenCapture`、不清 `Accessibility`（`tccutil reset` 的**服务名按服务不同且大小写敏感**），文案与实际动作不符、用户白忙 → 按服务分流 + 辅助功能行补独立重置入口；**(c)** 真因是 **TCC 授权按进程快照**（勾选时进程已在跑，拿不到新授权，必须重启进程）**× ad-hoc 签名 cdhash 每次 CI 都变**（记录按「路径 + cdhash」绑定，升级后旧记录失效，而系统设置界面仍显示为开）。顺带确认**辅助功能对本应用并非功能必需** —— 空闲检测走 `CGEventSourceSecondsSinceLastEventType`，**不需要**该权限，未授权不影响计时准确性，它只用于设置页状态显示（已写进文案，避免用户为「修好显示」折腾权限）。③ **updater 依赖钉死 `=2.12.0`**：实测版本边界 —— ≤2.12.0 只要 tauri 2.10 / Rust 1.77.2 / edition 2021，**2.13.0+ 要 Rust 1.90 + edition 2024**；裸写 `"2"` 会解析到 2.14.x 直接编不过，故显式 `=` 锁定。④ **CI 出 `latest.json`**：三个 `tauri-action` 步骤一律 `includeUpdaterJson: false` —— 该输入名**真实存在**（`action.yml`），而拟用的 `uploadUpdaterJson` **根本不存在**，Actions 对未知输入只 warning 不报错，会导致三平台各自生成、互相覆盖；改由独立 `updater-json` job（`needs: [windows, linux]`）汇总产物统一生成。`pub_date` 必须**严格 RFC3339**：`OffsetDateTime::parse(..., Rfc3339)` 的解析错误会变成 `DeError` **中断整个检查**，故用 `date -u +%Y-%m-%dT%H:%M:%SZ` 生成 + 正则守卫 + 空值直接省略（`github.event.repository.updated_at` **不是**严格 RFC3339，用它会让所有客户端检查更新全灭）。新增 `.github/scripts/gen_latest_json.py`（`pick_one()` 对 0 匹配 / 多匹配都报错，缺 `.sig` 直接 `::error::` + exit 1；URL 用固定 tag 而非 `/latest/download/`）。⑤ **`.gitignore` 的 `scripts/` 会匹配任意层级**，把 `.github/scripts/` 一起吞掉 —— 本地 `ls` 一切正常、CI 才报「文件不存在」，已锚定为 **`/scripts/`**；另加 `*.key` / `*.key.pub` / `.tauri/` 保护私钥（`~/.tauri/screentime-pro.key` 丢了 = 已安装用户**永久**收不到更新）。**验证**：`cargo check --lib` 零警告（本机 + 显式 `--target x86_64-pc-windows-msvc`）/ `cargo test --lib` **46 passed / 0 failed / 5 ignored** / `vue-tsc --noEmit` 零错误 / `vite build` 通过；**IPC 精确对账 89 = 89**（注册 / 定义 / 去重后各 89，无缺无多；本版新增 `take_capture_ready`）；i18n zh/en **360 = 360** 叶子键、差异 0。Linux 分支无法直接 `cargo check --target`（缺 pkg-config 会得到**假失败**），改走独立交叉探针（`#[path]` 引真实代码 + 等宽 shim + **反证**：注入 `BundleType::AppImageXXX` 得 E0599、类型错得 E0308，探针自身还踩过 E0107/E0599 两个坑 —— `BundleType` 只 derive `Clone` **无 `Copy`**，须 `RefCell` + `.borrow().clone()`）；`latest.json` 用**真实** `RemoteRelease` 反序列化验证 + 三组反证（坏 `pub_date` 被拒、缺平台被拦、`v` 前缀被 `parse_version` 正确 trim）；CI YAML 解析后三个既有 job 步骤数不变（6/7/8），三份 releaseBody SHA256 相同（`b7fd6b0ef1dc8e7e…` / 10,431 字节 / 96 行 —— 本版补入截图链路两 P0 后从 49 行扩写，用 YAML 解析器逐份比对 `with.releaseBody` 且与本地源文件逐字相同）。⚠️ **本版 macOS 侧改动仍未经真机目视复验**（授权提示状态与重置按钮实际落点）。⚠️ **首次启用前必做**：GitHub Secret `TAURI_SIGNING_PRIVATE_KEY` 未配 → CI 出包签名步骤失败；Gitee 的 `latest` Release 需手工上传 `latest.json`（CI 目前只传 GitHub）。⑥ **截图链路两个 P0 + 两个 P1（10-29 补入本版）**：**(a) 截完图进程直接消失** —— 下载校验在拉不到 `.sha256` 时 `return true` 放行、且只看 HTTP 200 不看字节数 → 残缺 dylib 被当成功；落盘非原子直写目标路径，半截文件被 `is_file()` 认定「已就绪」，**此后每次启动都崩**；`ort::setup_api()` 对 `OrtGetApiBase` 缺失 / `GetApi` 返 null 用内建 `expect`，而 release 是 `panic = "abort"` → `process::abort()`，无 Err 出口。修法四层：原子落盘（`.tmp` + 体积闸门 8MB + 摘要三态 + 回读长度复核 + `rename`）/ 新增 `looks_like_ort_lib`（体积 + 平台魔数 + **真 dlopen 调 `OrtGetApiBase`·`GetApi`**，按「路径,长度,mtime」缓存）/ `ensure_env` 先体检且失败不写 `ENV_READY` / `panic` 改回 **`unwind`** + 两个 ort 入口 `catch_unwind`；`strip` 改 `"debuginfo"` 保留行号。**(b) 第一次截图只有半个屏幕** —— 遮罩窗懒创建时 WebView 还在加载 SPA，`emit_to` 即发即弃而监听器未注册 → 事件丢弃 → `meta` 恒 null、`vw/vh` 停在 800×600 → 全选半屏、缩放比例错。修法：Rust 存载荷 + 新增 **`take_capture_ready`**、前端监听注册后主动拉一次兜底；`startSession` 单入口去重 + `sessionGeneration` 代际守卫（每个 `await` 后复查）；`nextTick` + 一帧 `rAF` 再取几何；`cw/ch` 由载荷宽高派生、`k` 用载荷 `scale_factor`。**(c) 两个 P1**：锁屏进程（`loginwindow` / `LockApp` / `LogonUI` / `gdm`·`sddm` 等）命中即结束会话并跳过本 tick（**精确名匹配**，不用 `contains("lock")` 以免误杀 `unlock-app`）；分类失败由「写入永久 LRU」改为**负缓存 + 10 分钟 TTL**（拿到确定分类即清除负缓存）。**验证**：`cargo test --lib` **46 passed**；`panic = "unwind"` 另做 **release 档实测**（`cargo test --release`，`lto=true` 全量重编 14 分 04 秒 → `1 passed`）—— dev 档默认即 unwind，只有这次是对着真正发布用的 profile 验的。**发布落点**：⏳ **待填**（v1.2.11 尚未打 tag —— 发版后回填 tag/commit、CI run、双端 Release id 与资产体积）。 |
| **v1.2.10** | 2026-10-26 | 🐞 **修复版（macOS 交互体验专项；Windows / Linux 零功能改动）** | **六项修复 + 一项新增，全部落在 macOS 观感与授权体验**。① **浮窗浅色外观白字看不清（P0）**：CSS 全按深色背景定标、**未跟随 `prefers-color-scheme`**，浅色壁纸玻璃底上白字仅 **1.36:1**（AA 正文线 4.5:1）；**降 alpha 无解**（0.48 仍 3.40:1、0.80 也才 3.9，数学上过不了 4.5），**唯一出路是反色**。新增 light 档（白遮罩 + `#1c1c1e` = NSColor.labelColor 浅色值），**只挂 `.has-blur`（仅 macOS）**——Windows 无系统材质跟随 appearance，且反色在 Win11 Bloom `rgb(46,32,78)` 上从 16.78:1 掉到 **6.32:1**（净亏 10.5）并把胶囊变成 `srgb(161,155,175)` 灰白板。配色按 v1.2.8 深色真机实测**反推材质后底下界**（L≈95/71 ÷ 0.52 → 183/137，取 137 保守）扫 130~255 取最差：主数字 10.38 / 标签 5.16 / 网速↓ 4.74 / 网速↑ 4.82 / 截图 5.49，全过 AA（网速色因此加深 `#0a658c`→`#055a70`、`#8a4d08`→`#7a4405`）。② **浮窗高度/圆角两个源**：Rust `set_size` 下发 36/44 与 CSS 硬编码 `height:36px`/`.is-glass{height:44px}` 并存 → 冷启动与开关翻转时胶囊底部露 **8px 系统材质**、材质 radius 22 vs CSS 18 呈纵向双弧；改 `height:100%` + `border-radius:999px` 并删 `.is-glass` 里的 44/22，**高度只剩一处定义**（与 v1.2.8 对宽度的改造同构）。③ **菜单栏图标浅色栏显脏灰**：托盘取彩色 App 图标（alpha=255 占 90.6%），浅色栏 **1.91:1**；改 template 剪影图（纯黑 + alpha 圆环 + 圆心），系统按栏明暗染色。新增 `icons/trayTemplate.png`(22²)/`@2x`(44²)，4x 超采样 + LANCZOS，覆盖率 **25.0%/25.1%**（理论 24.8%，误差 <0.3%）；macOS 分支内嵌 **@2x**（`tray-icon 0.24.2` 的 macOS 实现是单张 `NSImage::initWithData`，无法表达 1x/2x；系统压到固定 18pt，44px 下采样更锐利）。④ **检测不到更新（三独立成因）**：**(a)** 前端只有一个 `setTimeout` → 常驻托盘等于「进程一生只查一次」，改 6h `setInterval`；**(b)** 时间戳在「抓取成功」后就写、**含「已是最新」**，烧掉接下来 24h → 改为「确认远端状态」后才写、节流 24h→6h；**(c)** `reqwest` 关掉 `default-features` **连带丢 `system-proxy`**（`reqwest-0.12.28/Cargo.toml:101-106`），只认 `HTTP_PROXY` 环境变量、**不读系统代理** —— Clash/Surge 默认改的正是系统代理，用户以为「开着代理」而进程直连出境 → 补回该 feature（`cargo tree -e features` 复核 `client-proxy-system` 已启用；代价 4 个纯系统绑定 crate，无新 TLS）。另：三通道抓取（GitHub atom → GitHub REST → **Gitee 镜像**）全失败才算失败；每条通道加 `is_version_tag` 校验（`ocr-runtime` 这类资源型 Release 会让前端弹「发现新版本 ocr-runtime」死链）；`semver_gt` 修正 dismissed 自愈（依赖「相等返回 false」）；错误正文按**字符**截断（`String::truncate` 按字节切非 char 边界会 panic）。⑤ **权限弹窗反复弹**：删启动 3 秒预请求（单信号 `CGPreflight` 判据，已授权者也被再弹），改首次截图由 `ensure_ready` 按需请求、启动只静默查询；`check_permissions` 屏幕录制改**双信号口径**（`CGPreflight` ∨ 窗口标题探针）与截图侧一致，修正「升级后失效」被误判成「从未授权」；横幅 dismiss 标记落盘 localStorage、focus 回调由「accessibility 为真就清标记」改**边沿触发**。⑥ **浮窗材质层只增不减**：`window-vibrancy 0.8.1` 的 `apply` **不去重**（每次新建 `NSVisualEffectView` + `addSubview`）、`clear` 走 `viewWithTag:` **一次只摘一层** → apply N 次 = N 层，关玻璃后剩余层永久留下（「擦不掉的灰板」）；改 apply 前循环清到干净、`!glass` 分支同样循环清，以 `Ok(false)` 收尾（**有界**）。**新增**：设置页**权限中心**（仅 macOS，只读）—— 屏幕录制/辅助功能真实状态 + 手动刷新 + 「授予」（跳系统设置）/「重置并重启」，刻意**不轮询**（未放行时 `check_permissions` 会 fork `codesign`/`xattr`，1Hz 代价过高），含 ad-hoc 签名专项提示（升级后授权失效的物理成因是 cdhash 每次构建都变）。**另**：`tauri.conf.json` 给 float 补 `x/y: 24`（`tao-0.35.3/platform_impl/macos/window.rs:331` 无 position 时兜底 `ns_window.center()`，而 float 340 / main 1040 且 main 自身 center → 首开残影压在主窗口正中）；`height`/`minHeight` **刻意维持 36**（`window.show()` @lib.rs:835 早于 webview `onMounted→fitWidth` @FloatBar.vue:545，conf 写 44 会让非玻璃用户看见一帧 44px；玻璃档 44 已由 setup 的 `set_size(cur_w,44)` 在 show 前落定）。**验证**：`cargo check` 零警告 / `cargo test --lib` **35 passed / 0 failed / 4 ignored**（本版新增 11 单测）/ `vue-tsc --noEmit` 零错误；macOS 代码经 `aarch64-apple-darwin` 交叉探针 + 双向反证（`new_owned`→`new_owned_XXX` E0599、`into_raw()`→`as_raw()` E0308）；CSS 特异性矩阵脚本核验 light 块 **9 条全挂 `.has-blur`**（Windows 零波及）且每条都赢过暗色档（含 2 条同特异性靠源码顺序取胜）；i18n zh/en 各 **444** 叶子键、差异 0（本版净增 14）。**IPC 总数 85**（本版未增减）。⚠️ **macOS 侧未经真机目视复验**（浅色档实际材质亮度 / 模板图观感 / 权限中心文案是否被截断）。**发布落点**：tag / commit `d473c0368e873bb0e234a247921578db404df328`（轻量 tag `v1.2.10`）；CI run `40303749634` 三平台 全 success；GitHub Release `424081976` **6 资产 / 195.94 MiB**（AppImage 99.16 / exe 21.70 / rpm 18.92 / deb 18.92 / dmg 18.92 / app.tar.gz 18.31）；Gitee Release `1242881` **5 附件 / 96.78 MiB**（+2 自动源码包；AppImage 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供）；Gitee 按「只留最新一版 + ocr-runtime」约定已删旧版 v1.2.8（id 1241841，释放 96.75 MiB），现存 `ocr-runtime` + `v1.2.10`，配额 **166.27 / 1024 MiB（16.2%）**；5 个下载链接 HEAD 复核 HTTP 200 且 `Content-Length` 与本地字节逐项相符。 |
| **v1.2.8** | 2026-10-26 | 🐞 **修复版（macOS 15 悬浮窗玻璃右端 3px + 双弧）** | **macOS 15 悬浮窗玻璃「右端溢 3px 灰边 + 右角双弧」P0 修复**。根因：**两层同尺寸且都带 `border-radius`** —— 外层 `.float-bar`（铺满窗口、画圆角 + 边框）与内层 `.f-content`（又画一次圆角）**曲率中心不重合** → 右端呈双弧；同时外层 `width:100%` 在全局 `box-sizing:border-box` 下把内容区撑得比窗口窄 2px，而 `NSVisualEffectView` 按**窗口矩形**绘制、CSS 只覆盖到内容区 → 右端露出一条约 3px **未被 CSS 覆盖的材质原色带**（浅色壁纸上是灰边，深色上不易察觉）。修法：① **双层职责分离** —— 外层只管铺满 + 居中（`width:100%` / `justify-content:center` / 不参与测量），内层只管真实尺寸（`width:max-content` / `flex:none` / 唯一被 `ResizeObserver` 测量的元素），**圆角与边框只保留外层一次**；② `WIDTH_SLACK = 2` 语义明确为「2 × 外层边框宽度」，窗口宽 = 内层实测宽 + 2，右端缝隙消失；③ 材质换档 `HudWindow`(13) → **`UnderWindowBackground`(21)** —— 前者本身偏灰、暗色遮罩重，浅色壁纸上呈「灰板」而非玻璃；④ 新增 `native_blur: bool` 做**配色分档**：原生模糊可用（Liquid / Vibrancy）时压低 CSS 背景不透明度、对比度交给系统材质，不可用（Acrylic / None）时由 CSS 全权承担（沿用 v1.2.2 结论：Windows 不调系统材质）；⑤ `translucency` 随 `FloatGlassSupport` 下发（Liquid 0.85 / Vibrancy 0.55 / 其余 0.0），**本版前端未消费**，留待 macOS 26 真机对比度数据到位后再接。IPC 总数 **85**（本版未增减；⚠️ 此前 `CONVENTIONS` 写的 84 是**错的**，已按 `generate_handler!` 实测校正）。**验证**：`cargo check` 零警告 / `vue-tsc --noEmit` 零错误；macOS 分支在本机（Windows）无法直接编译，另建 **`float-glass-probe` 交叉编译探针**（`cargo check --target aarch64-apple-darwin` + `#[path]` 引真实源文件）编译通过，并用两次**注入错误反向验证**确认探针确实在编译 macOS 分支而非跳过（`UnderWindowBackground`→`...XXX` 报 E0599；`Some(FLOAT_RADIUS_GLASS)`→`Some("22")` 报 E0308）。⚠️ **macOS 15 真机观感未复验**：右端灰边是否消失 / 玻璃通透度 / 13px 文字在浅色壁纸上的对比度（≥4.5:1），须在 Mac 上目视确认。**发布落点**：tag / commit `bd58503`（轻量 tag `v1.2.8`）；CI run `40266414622` 三平台全 success；GitHub Release `423843748` **6 资产 / 195.90 MiB**（AppImage 99.15 / exe 21.70 / rpm 18.92 / dmg 18.91 / deb 18.91 / app.tar.gz 18.30 MiB）；Gitee Release `1241841` **5 附件 / 96.75 MiB**（+2 自动源码包；AppImage 99.15 MiB 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供）；Gitee 按「只留最新一版 + ocr-runtime」约定已删旧版 v1.2.7（id 1232618，释放 96.74 MiB），现存 `ocr-runtime` + `v1.2.8`，配额 **166.24 / 1024 MiB（16.2%）**。5 个下载链接 HEAD 复核 HTTP 200 且 `Content-Length` 与本地字节逐项相符。 |
| **v1.2.7** | 2026-10-23 | 🐞 **累积修复版（v1.2.3 ~ v1.2.6 四版合并发布）** | **本版跳过 v1.2.3 ~ v1.2.6 四个中间版本号**（远端上一版为 v1.2.2），全部改动一次交付。**三类「静默失效」**：① **设置页初始化竞态（丢更新 + 反向数据损坏，三处同源）** —— `ref.value = await load()` 整体替换冲掉用户改动；提交时又发整个本地对象（初值全是默认值），把后端本是 `true` 的开关一并写成 `false` 并持久化（实测只点「显示网速」→ 另 4 个字段被静默关闭写库）。统一改 **「权威基线 + 用户差量」**（`baseline` + `dirty: Set<keyof T>`），覆盖状态栏（2 写入点 + 托盘推送）、截图配置（4 写入点 + 2 个 v-model 数值项）、通用设置表单、自动备份开关。② **截图遮罩窗抢前台致采集静默停止（P0）** —— `visible:false` + `focus:true` 的隐藏窗创建即成为前台且不让出，`GetForegroundWindow()` 恒返回它、采样每 tick 命中白名单跳过（修复前 6 分钟跳过 **833 次**、采集 **0 次**；修复后 40 秒跳过 **0 次**、采集 **32 次**）。修复：`focus` 改 `false` + 采集侧「前台不可见即跳过」兜底 + 收尾主动让出焦点。③ **OCR 行排序违反全序 panic** —— 成对阈值 `(a.h+b.h)/2×0.6` 致 A≈B、B≈C 却 A<C，改三段式（y 中心排 → 全局常量阈值归并行号 → 按 (行号,x) 排）。**其他修复**：液态玻璃浮窗中浅色壁纸对比度（2.69:1 → 逐像素定标压暗 0.48，四项全过 WCAG AA）；macOS 设置面板图标彩色噪点（`icp4/icp5`+PNG → `ic04/ic05`+ARGB，与 `iconutil` 字节级等价）；桌宠皮肤选择被静默改回默认（注册期误校验 `activeId`，非首张皮肤必丢）。**优化**：安装包 **23.31MB → 8.72MB（−62.6%）**（补 `[profile.release]`：lto/strip/opt-level=s/panic=abort）+ 桌宠图 PNG→WebP **5.30MB → 0.64MB（−88%，alpha MAE=0.000）**；WAL 稳态 **4.13MB → 1.05MB（−75%）**；写库失败不再静默丢弃；日志噪音治理（9376 条占 98% 的常态 WARN 降噪）；停写 `daily_summaries` 死表。**新增**：启动 15s 后自动检查更新 + 首页可关闭提示横条（24h 后端节流、失败全静默、同版本只提示一次；刻意**不做应用内自动升级** —— updater 需长期密钥托管，丢失即全体用户只能重装）。IPC 总数 **84**（本批未增减）。**验证**：`verify_v127_init_race.py` 18/18、`verify_v127_residual_race.py` 6/6、`verify_capture_no_focus.py` 4/4、`human_regression.py` 24/25（唯一失败 = QuickAssist 占前台锁的环境干扰，非产品缺陷）。**发布落点**：tag / commit `e704b2d`（轻量 tag `v1.2.7`）；CI run `39906361489` 三平台全 success；GitHub Release `421483547` **6 资产 / 195.89 MiB**（AppImage 99.15 / exe 21.69 / app.tar.gz 18.30 / deb 18.91 / dmg 18.91 / rpm 18.91 MiB）；Gitee Release `1232618` **7 附件**（exe 21.69 / dmg 18.91 / app.tar.gz 18.30 / deb 18.91 / rpm 18.91 MiB，合计 96.74 MiB + 2 自动源码包；AppImage 99.15 MiB 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供）；Gitee 按「只留最新两版 + ocr-runtime」约定已删旧版 v1.2.1（id 1221109）与 v1.2.2（id 1225950），现存 ocr-runtime + v1.2.7，配额 166.23 / 1024 MiB（16.2%） |
| **v1.2.2** | 2026-10-21 | ✨+🐞 **液态玻璃 + 五项修复 + 三项功能精简** | **悬浮窗液态玻璃（新功能）**：浮窗玻璃开关打开后从 36px/圆角18 放大为 **44px/圆角22 胶囊形** + 高透光材质。macOS 26+ 走 `NSGlassEffectView`（半透明+背景模糊+**真折射**），< 26 回落 `NSVisualEffectView`；**Windows 明确不调任何系统材质**——真机像素实测 Acrylic/DWM backdrop 对无边框窗口渲染成**不透明色块**（背景亮度 255 与 70 时浮窗恒 212，透光率 **0.001**），反而不如纯 CSS（**0.850**），故停用系统材质、视觉 100% 交给 CSS（实测玻璃 0.800 vs 普通 0.207 = 3.86 倍）。**修复四项**：① **macOS 截图遮罩缺菜单栏行 / 「全屏变画中画」（P0）**——tao 的 `always_on_top` 只映射到 `NSFloatingWindowLevel`(3)，低于菜单栏 24 级，AppKit 遂把 frame 约束进 `visibleFrame`（扣掉菜单栏那条），一条规则产生两个症状；新增 `screenshot/capture_window.rs` 把 level 提到 `NSScreenSaverWindowLevel`(1000)，`show()` 前调用、`hide` 时恢复（非 macOS 空实现）。② **Windows 液态玻璃矩形边框阴影**——浮窗窗口 `width:max-content` + 高度恰好 44px，窗口边界**紧贴胶囊**，外扩 `box-shadow` 被窗口矩形裁掉只剩四角暗块，改为只用 inset 内高光。③ **macOS 状态灯仍恒橙**——v1.2.1 的内存门槛 0.8 用 `>=` 判断，而 macOS 内存日常基线即 70~80%，门槛与常态线重合成了死阈值；改为 CPU 独立决定基础档位、内存只做高水位抬升。④ **macOS Dock 图标偏大**——`icon.icns` 图形 100% 铺满画布，Big Sur 起规范要求约 80.5%，已按规范重绘。**功能精简（用户要求）三项**：移除「重复上次截图」整链（设置页入口 + IPC `screenshot_repeat_region` + `last_region` 状态 + `screenshot_commit` 的 `region` 入参 + `save_cropped`，**截图 IPC 22→21**）、移除设置页「立即截图」按钮（触发入口保留浮窗与快捷键）、**截图投影功能整体下线**（`ScreenshotConfig.shadow` 配置键 8→7、`default_shadow`、工具栏开关、canvas 投影绘制与四周留白全删，导出图恒无投影）。**IPC 总数 82**（+`float_glass_support` −`screenshot_repeat_region`）。**验证**：`cargo check` 零警告、`vue-tsc --noEmit` 零错误、IPC 实测复核 82、i18n zh/en 各 425 键对齐。**发布落点**：tag / commit `0a0cb4d`（轻量 tag `v1.2.2`）；CI run `39574377148`（#71）三平台全 success；GitHub Release `419351846` **6 资产 / 241.6 MiB**（AppImage 107.59 / rpm 27.30 / deb 27.29 / exe 27.22 / dmg 26.56 / app.tar.gz 25.62 MiB）；Gitee Release `1225950` **5 附件 / 134.0 MiB**（+2 自动源码包，AppImage 仅 GitHub）；Gitee 已同步（按「只留最新两版」约定已删旧版 v1.2.0 / id 1214841，现存 ocr-runtime + v1.2.1 + v1.2.2） |
| **v1.2.1** | 2026-10-20 | 🐞 **修复版（状态栏离屏 + 自家浮窗被录制 + macOS 灯不变色）** | **三处跨平台实机修复**（前两处 Windows，第三处 macOS）。① **状态栏开了却看不到（P0）**：浮窗 localStorage `float_pos` 保存的是副屏还在时的负坐标（历史 `x=-643/-900/-2157`），副屏移除/布局变化/分辨率缩小后被**无校验恢复**，窗口整个落到屏幕外（实测单屏 1536×864 机器上物理坐标 `(-695,159)`），用户无抓手拖回。修复：`float_window.rs` 新增 `clamp_to_visible_area`，在 show/move/resize 三路径后用**物理像素**枚举显示器，窗口与任一屏水平重叠不足自身宽 1/3 即回落主屏右上角（右/上各留 24px）；物理像素判定规避多屏混合 DPI 歧义，屏内不动用户位置，已本机移回验证显示正常。② **自家浮窗被录制成应用**：顶部「记录中 screentime-pro · ScreenTime Float」。辅助窗口与主窗口同进程同 exe，在其上按下（浮窗 startDragging）会短暂成为前台，旧实现无差别采集入库（macOS 浮窗不夺 frontmost 故无此问题）。修复：`tracker/windows.rs` 新增 `SELF_HELPER_TITLES` 标题过滤，命中即 NoForeground 跳过、不建会话；主窗口不过滤。③ **macOS 状态灯恒定橙色不变色**：v1.2.0 负载取 `peak=max(cpu,mem)`，macOS 内存长期 70~80%（wired/compressor/文件缓存，系统常态）把峰值钉在橙档、CPU 回落不变绿。修复：`float/FloatBar.vue` loadLevel 改为 CPU 瞬时主信号，内存 `<80%`（`MEM_WARN`）不参与、`≥80%` 才抬升档位（80~85% 深橙、≥85% 红），五档阈值不变。IPC 总数不变（**82**）。**发布落点**：tag / commit `15114da`（annotated）；CI run `39366037767` 三平台全 success；GitHub Release `417979506` **6 资产 / 242.5 MiB**（rpm 27.31 / dmg 27.16 / app.tar.gz 25.87 / deb 27.30 / exe 27.22 / AppImage 107.60 MiB）；Gitee Release `1221109` **5 附件 / 134.9 MiB**（+2 自动源码包，AppImage 仅 GitHub）；发版后按约定删 Gitee 旧版 v1.1.1（id 1212859），现存 ocr-runtime + v1.2.0 + v1.2.1 |
| **v1.2.0** | 2026-10-18 | ✨ **功能增强版（多屏截图 + 浮窗负载状态灯）** | **多屏截图「鼠标在哪截哪屏」+ 浮窗负载状态灯 + 代码体检清理**。① **多屏截图（微信式 Alt+A）**：截图从「固定主屏」改为「抓光标停靠的那块屏」，新增 `screenshot/cursor.rs`（平台原生坐标的全局光标位置：Windows `GetCursorPos` / macOS `CGEventGetLocation` / Linux X11 `query_pointer`），xcap 用 `Monitor::from_point`、macOS SCK 用 `SCDisplay::frame().contains` 选屏，均回落主屏/首屏；顺带修复多屏异 DPI 下抓副屏拿错 scale 的遮罩窗错位隐患。② **浮窗负载状态灯**：最左侧状态点由固定 accent 橙改为按系统负载动态变色（负载取 CPU/内存较高者，5 档 + unknown 灰，阈值 0.15/0.35/0.65/0.85，0.35s 平滑过渡，tooltip 显示档位 + 实时百分比）。③ **代码体检清理（凌霄渡体检后续）**：删 3 处死代码（孤儿组件 `PetBody.vue`、`system_load/linux.rs` 占位函数 + `procfs` 依赖、`float_window.rs` 两个死 IPC 命令）；消除 33 处 `Mutex::lock().unwrap()` 违规；清理 `error.rs` 半死代码；浮窗移除「重复上次区域」按钮。IPC 84 → **82**。**发布落点**：tag / commit `4ad2ca3`；CI run `39096674417` 三平台全 success；GitHub Release `416228297` **6 资产 / 242.4 MiB**（rpm 27.30 / dmg 27.17 / app.tar.gz 25.88 / deb 27.30 / exe 27.22 / AppImage 107.59 MiB）；Gitee Release `1214841` **4 附件 / 108.7 MiB**（AppImage 超单文件 100 MB 上限，仅 GitHub 提供）；发版后按约定删 Gitee 旧版 v1.0.0（id 1173888），现存 ocr-runtime + v1.1.1 + v1.2.0 |
| **v1.1.1** | 2026-10-17 | 🐞 **修复版（macOS 出图尺寸 + 移除长图）** | **修复 macOS 截图「小窗口快照」（P0）+ 移除滑动截长图**。① **macOS 出图尺寸（P0）**：`screenshot/macos_sck.rs` 构建 `SCStreamConfiguration` 时未设宽高，Apple 默认 1920×1080，Retina 屏（真实 3456×2234）冻结帧恒为 1920×1080、遮罩窗只盖左上角；现按「`contentRect`（点）× `point_pixel_scale`」显式设 `with_width/with_height`（向上取整），抓后做 ±2px 尺寸自检，超差回落 xcap。② **多显示器原点透传**：遮罩窗坐标由写死 `0,0` 改为透传显示器真实原点（副屏在主屏左侧/上方时原点为负）。③ **几何口径统一物理像素**：原先混用「逻辑点/物理像素」致高分屏冻结帧对不齐。④ **移除滑动截长图**（v1.0.0 引入）：遮罩窗是置顶窗，本身即滚动目标屏幕的遮挡物，用户无法滚动下方页面，架构内不可达；删除 `screenshot/long.rs` 全量（-1084 行）。⑤ **工程收口**：`console→log` 统一日志通道、规则新增 `enabled` 补传、「今天」按钮单日刷新、5 个死命令清理；IPC 95→**84**（移除长图 4 + 清理 commands 7）。**发布落点**：tag / commit `ac8a172`；CI run `39021234836` 三平台全 success；GitHub Release `415702872` **6 资产 / 254.4 MiB**（exe 28.55 / dmg 28.49 / app.tar.gz 27.14 / deb 28.63 / rpm 28.63 / AppImage 112.82 MiB）；Gitee Release `1212859` **4 附件 / 113.9 MiB**（AppImage 超单文件 100 MB 上限，仅 GitHub 提供）；发版后按约定删 Gitee 旧版 v0.9.6（id 1159180），现存 ocr-runtime + v1.0.0 + v1.1.1 |
| **v1.0.0** | 2026-09-29 | 🎉 **首个正式版（滑动截长图）** | **新增滑动截长图 + 修复 macOS 截图画中画（Retina 几何）+ 文字标注敲定后可再拖动**（v0.9.7 后 5 个提交）。① **滑动截长图**：截图工具条新增「长图」按钮——框选后进入长图面板，手动滚动页面逐屏续捕，Rust 侧重叠检测自动拼接（`screenshot/long.rs`：探针行=新图顶 1/8、底图底部 600px 带内滑动、列采样 8px、通道容差 12、取最低匹配=最短滚动；公式 `skip_in_new = base.height − (match_y − probe_y)`），四件套 IPC `screenshot_long_start/capture/finish/cancel`（88→**92**）；**首屏必须用冻结帧**（遮罩亮着抓屏会拍到遮罩自身），后续帧先藏遮罩 180ms 再抓；完成走 `screenshot_commit` 复用剪贴板/存盘/DB/历史全链路；前端 Enter=续捕、Shift+Enter=完成、Esc=退出。② **macOS 截图画中画**：Retina 屏逻辑像素↔物理像素 2x 混用导致框选几何错位，统一换算后落帧（commit `d7ee13a`）。③ **文字标注**：双击敲定后可继续拖动调整位置。④ **工程收口**：子进程统一 `proc::hidden`（裸 Command::new 清零）；跨平台 cfg 收口到`system_load/platform` 与 `screenshot/platform`。**发布落点**：tag / commit `c703284`；CI run `36530432030` 三平台全 success；GitHub Release `398870240` **6 资产 / 241.1 MiB**（exe 27.27 / dmg 27.22 / app.tar.gz 25.93 / deb 27.26 / rpm 27.26 / AppImage 107.56 MiB）；Gitee Release `1173888` **5 附件 / 134.9 MiB**（AppImage 112.8MB 超单文件上限，仅 GitHub 提供）；发版后按约定删 Gitee 旧版 v0.9.4（id 1157170），现存 ocr-runtime + v0.9.6 + v1.0.0 |
| **v0.9.7** | 2026-09-22 | 🐞 **四缺陷修复版** | **修复 Windows 应用名重复 + macOS「Item-0」+ 截图重入 + 截图历史单选失效**（四项均为用户实测反馈，2026-09-22 修复）。① **Windows 录制应用名重复**：列表显示「ScreenTime Pro · ScreenTime Pro」——根因 `tracker/windows.rs` 把 `name` 填成窗口标题，而 UI 渲染「name · 窗口标题」，两者必然相同；现 `name` 改用进程名（去 `.exe` 后缀），窗口标题匹配职责由 `window_title` 字段独立承担（分类器匹配 5 字段含 process_name，规则不受影响）。② **macOS 状态栏「Item-0」**：前台应用带 NSStatusItem 时，系统给状态栏项生成的占位标题「Item-0」被当成窗口标题记进库；现 `get_foreground_window_title` 加 `kCGWindowLayer==0` 过滤（与 `probe_foreign_titles` 口径一致）。③ **截图重入工具条入镜**：遮罩亮着时再按快捷键，旧冻结帧的工具条被截进新图；现 `begin_capture` 加 `CAPTURE_IN_FLIGHT` RAII 重入闸门（覆盖启动阶段）+ `SELF_OVERLAY_LABELS` 纳入 `capture` 窗口（覆盖框选期）。④ **截图历史单选失效**：`.shot-check` 是 `position:absolute` 但 `.shot-item` 漏 `position:relative`，勾选框全部脱锚到页面左上角叠成一团点不中；补锚 + 整卡可点。**发布落点**：见 git log（本版按用户要求仅产出 macOS 安装包，Gitee 同步与 Windows 安装暂缓） |
| **v0.9.6** | 2026-09-22 | 🐞 **弹窗交互修复版** | **修复设置页弹窗「确定」关不掉（P1）+「检查更新」标题缺版本号**。根因一：v0.9.4 为 macOS 权限弹窗加「重启应用」按钮时用 footer slot **覆盖**了 Modal 自带按钮，自定义「确定」只执行确认回调、**丢失了 Modal 自带按钮的 close() 行为**——v0.9.4 起设置页所有弹窗点「确定」均无反应（只能右上角 X / 点遮罩 / Esc 关闭）。修复（仅改 `src/views/Settings.vue`）：`onAlertConfirm` 补回 `alertOpen=false`，且**先关弹窗再跑回调**（回调里常再弹「已清理」等结果弹窗，顺序反了会被误关）。根因二：「检查更新」弹窗标题 `t("settings.upToDate")` **漏传 `{current}` 插值参数**，标题渲染成「已是最新版本（v）」；补传后正确显示「已是最新版本（v0.9.6）」。本版应用功能与 v0.9.5 完全一致。**发布落点**：tag / commit `c2bff2e`（轻量 tag `v0.9.6`）；CI run `35682125178` 三平台全 success（9m20s）；GitHub Release `393430375`（**6 资产 / 241.5 MiB**：exe 28.51 / dmg 28.42 / app.tar.gz 27.07 / deb 28.47 / rpm 28.47 MB / AppImage 112.66 MB）；Gitee Release `1159180`（**5 附件 / 134.4 MiB**，AppImage 超 Gitee 单文件 100 MB 上限仅 GitHub 提供）；本机已静默安装并验证（注册表 / exe 版本串 / 启动日志均 0.9.6）；Gitee 旧版 v0.9.3（id 1156896）已按「只留最新两版」约定删除 |
| **v0.9.5** | 2026-09-22 | 🔧 **Windows 升级卸载修复版** | **修复「升级时提示无法卸载!」（P0）**。根因：NSIS 卸载钩子 `SCREENTIME_KILL_APP` 固定 3 轮 kill + 500ms **不复查进程是否真正退出**——安全软件挂钩 / 内核延迟释放 exe 映像句柄时，1.5 秒窗口内进程仍占用主程序文件，NSIS `Delete` **静默失败**（不报错不中断），卸载器 rc=0 返回但 exe 残留，升级安装器 `PageLeaveReinstall` 检测 `${FileExists} exe` 命中即弹「无法卸载!」并中止（2026-09-21 两次升级实测复现，0.9.1 文件/注册表/快捷方式全部原样保留）。修复（仅改 `src-tauri/windows/hooks.nsh`）：① 杀进程重写为**轮询 10 轮「kill → 500ms → 复查」**，进程消失即 `${ExitFor}`，耗尽后 `nsExec taskkill /F /T /IM` 强杀兜底再等 1s；② 新增 `SCREENTIME_ENSURE_EXE_GONE`（POSTUNINSTALL）——exe 仍在 → `SetErrorLevel 1 + Quit` 显式 rc=1，安装器视为「用户取消」走豁免路径静默返回（NSIS `Abort` 实测 rc=2 不在豁免列表，必须用 `SetErrorLevel+Quit`）。本版应用功能与 v0.9.4 完全一致。**发布落点**：tag / commit `7eb18bf`；CI run `35675298738` 三平台全 success；GitHub Release `393392844`（6 资产）；本机已静默安装验证（注册表 / exe 版本串 / 启动日志均 0.9.5） |
| **v0.9.4** | 2026-09-20 | 🟣 **macOS 截图体验重做版**（二次重切） | **授权 UX 重做 + ScreenCaptureKit 引擎**。① **失败提示精简为一句话**——`macos.rs::ensure_ready` 失败返回 `__PERM__:<reason>` 短码（reason ∈ app_translocated / quarantined / adhoc_signature / not_granted），前端按 reason 映射一句话文案，完整证据转 `tracing::warn` 日志。② **紧凑授权弹窗 `PermissionDialog.vue`**——一句话原因 + 「去授权」/「重置权限并重启」两按钮，每 2 秒轮询 `screenshot_permission_status`，勾选后自动翻转「✅ 已授权，点此重启」，详细诊断折叠进「详情」区。③ **启动预请求授权**——`schedule_startup_permission_request` 启动 3 秒后后台预检，未授权则主动触发系统弹窗并 emit `screenshot-permission-changed`，让本应用提前出现在系统设置列表。④ **macOS 14+ SCK 引擎**——`screenshot/macos_sck.rs`：`SCShareableContent::get()` → `SCContentFilter` → `SCScreenshotManager::capture_image` 单帧，替代已废弃的 `CGWindowListCreateImage`（xcap 底层）；低版本自动回落 xcap。⑤ Info.plist 补 `NSScreenCaptureUsageDescription`（SCK 触发 TCC 弹窗必需键，缺失系统直接终止应用）。⑥ 新增权限四件套 IPC（**总数 84→88**）：`screenshot_permission_status` / `screenshot_request_permission` / `screenshot_open_permission_settings` / `screenshot_restart_app`。⑦ **P0×2 修复 macOS 启动秒崩**：SCK 链强链接 `@rpath/libswift_Concurrency.dylib` 但产物无 LC_RPATH → dyld SIGABRT。首次重切用 `src-tauri/.cargo/config.toml` 的 `[target.aarch64-apple-darwin] rustflags`——**复查证实无效**（tauri CLI 在仓库根 spawn cargo，cargo 配置发现只从 cwd 向上找，永远看不到 src-tauri/.cargo/）；二次重切改 **`build.rs` 注入 `cargo:rustc-link-arg-bins`**（cwd 无关，构建脚本直传 cargo，100% 生效），Windows 本地已验证指令输出。⑧ macOS `minimumSystemVersion` 10.15→**12.0**（`libswift_Concurrency.dylib` 为 macOS 12+ 系统组件，强链接下 10.15/11 无法启动）。⚠️ **已知限制不变**：未用 Developer ID 签名（用户无法购买 Apple 证书），每次升级后授权仍可能失效需重新授权。**发布落点（二次重切）**：commit 见 git log；**一次重切落点**：tag / commit `521b61f`；CI run `35554355978`；GitHub Release `392659386`；Gitee Release 重建。**首发落点（已删）**：commit `3395626`；CI run `35513505604`；GitHub Release `392440742`（6 资产 / 252.7 MiB）；Gitee Release `1156204`（5 附件 / 134.4 MiB）。 |
| **v0.9.3** | 2026-09-20 | 🔴 **macOS 截图修复版** | **macOS 屏幕录制授权判定重写 + 一键重置权限**。① 修复「系统设置里已勾选屏幕录制、应用仍报无法截图」（P0）—— 旧实现只依据 `CGPreflightScreenCaptureAccess()` **单信号**判定，而该系统接口存在**「授权已生效、却持续返回过期 false」**的已知行为（同进程内一旦为 false 可能一直为 false），会把有效授权误判为无权限；现改为**双信号判定**：官方预检为真 **或**「窗口标题探针」可读即放行（`CGWindowListCopyWindowInfo` + `kCGWindowLayer==0`，与窗口**内容**共用同一张 TCC 授权），命中时打 `warn` 日志便于统计复现率。② 修复「截出来只有桌面壁纸」—— 真实成因是**未取得屏幕录制授权**时系统会**主动抹掉其他窗口内容**（并非没截到），失败文案讲清成因并给出可照做的处置步骤（含「完全退出再打开」这一必须步骤）。③ 新增 `reset_screen_capture_permission` IPC（**总数 83→84**）与**「重置权限并重启」一键按钮**（权限弹窗 + 截图失败提示条）：自动执行 `tccutil reset ScreenCapture com.screentime.pro` 清脏授权记录并重启应用。④ macOS 截图逻辑独立为 `src-tauri/src/screenshot/macos.rs`（权限闸门 `ensure_ready` + 证据采集 `collect` + 重置 `reset_permission` 集中一处），失败文案按**实际检测证据分档**（App Translocation / 未签名 ad-hoc / 多副本安装各给处置，并打印运行路径与 codesign 诊断）。⑤ 🐞 修复窗口枚举返回的 `CFArray` 未 `CFRelease` 造成的内存泄漏。⚠️ **已知限制**：未使用 Developer ID 签名（ad-hoc 签名每次构建 cdhash 变化 → 系统视为新应用），**每次升级后授权可能失效**、需重新授权一次，而系统设置开关仍显示为「开」；根治需签名 + 公证。**发布落点**：tag / commit `beb17fd`（轻量 tag `v0.9.3`）；CI run `35503786492` 三平台全 success；GitHub Release `392387464`（**6 资产 / 240.6 MiB**：exe 28.49 / dmg 28.15 / app.tar.gz 26.83 / deb 28.44 / rpm 28.44 MB / AppImage 111.90 MB）；Gitee Release `1155845`（**5 附件 / 133.9 MiB**，AppImage 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供）；发版前删除 Gitee 旧版 v0.7.6 / v0.7.7 / v0.7.8 三个 Release（释放 165.2 MiB），配额现为 868.1 / 1024 MiB。 |
| **v0.9.2** | 2026-09-20 | 🔍 **可追溯性版** | **日志可追溯性改造 + 截图失败全局提示 + 内存·状态修复**。① 日志**每行带版本戳**（`logging.rs` 的 `VersionWriter` 包装 Writer，行首插 `vX.Y.Z`；前端经 `tauri-plugin-log.format()` 同带戳）——任意一行即可判定来源版本；② 新增**用户行为审计日志** —— `logging::audit(action, detail)` 写 `target="audit"`，落独立 `audit.<date>.log`（主 layer 用 `filter_fn` 排除、audit layer 收），9 处埋点（规则增删改 / 设置保存 / 状态栏配置 / 按设备备份清理 / 保留期清理 / 截图批量删除 / OCR 取字），**不含 window_title**（沿用隐私红线）；③ 保留期 `MAX_LOG_FILES` 3→**14**，清理由「仅启动跑一次」改为**启动 + 运行时每小时**双清理；④ **卸载前自动备份日志**：`src-tauri/windows/hooks.nsh` 的 `NSIS_HOOK_PREUNINSTALL` 把 `logs/` 复制到「文档\ScreenTimePro-Logs」（该宏在卸载器 `RmDir /r "$LOCALAPPDATA\com.screentime.pro"` **之前**执行，失败静默不阻断卸载）；⑤ **截图失败提升为主窗全局提示** —— Rust 侧原已 `emit_to("main","screenshot-error")` 但**前端无人监听**（事件空转），现改由 `App.vue` 全局监听 + 右下角 toast（权限类错误带「打开系统设置 / 重启应用」），Settings 侧重复监听已移除；⑥ 🐞 修复自动分类规则**反向覆盖**用户禁用项（`db::insert_rule` 原为 `ON CONFLICT DO UPDATE SET enabled=1`，改为新增 `db::ensure_rule()` 走 `INSERT OR IGNORE`）、3 处监听器未注销（`usePetHitMask` 2 + `Settings` 1）、选区过小时仍可取字/导出（`selTooSmall` 禁用）；⑦ 补齐 `.shot-toast` 样式（自 v0.8.0 起该提示条**完全没有 CSS**，一直是裸 div）。**IPC 总数 83**（本版未新增命令；上一版 v0.9.1 为 82）。**发布落点**：tag / commit `b5b2ae8`（轻量 tag `v0.9.2`）；CI run `35496168069` 三平台全 success；GitHub Release `392344703`（**6 资产 / 240.6 MiB**：exe 27.19 / dmg 26.87 / app.tar.gz 25.59 / deb 27.13 / rpm 27.13 / AppImage 106.71 MiB）；Gitee Release `1155479`（**5 附件 / 133.9 MiB**，AppImage 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供）；Gitee 全仓附件配额 899.5 / 1024 MiB。 |
| **v0.9.1** | 2026-09-18 | ✨ 功能版 | **截图历史多选 + macOS 截图权限闸门**。① **修复 macOS「截图后应用全部消失、只剩桌面」（P0）**：根因是截图前未预检系统「屏幕录制」TCC 权限 —— 无权限时 `CGWindowListCreateImage` 只返回桌面壁纸层，现象即「截完应用全不见」。现 `begin_capture` 先 `CGPreflightScreenCaptureAccess` 预检，未授权则 `CGRequestScreenCaptureAccess` 主动请求，仍未授权回**可读中文错误**（经 `screenshot-error` 事件）；设置页弹窗 + 「打开系统设置」直达「隐私与安全性 → 屏幕录制」，`open_privacy_settings` 跳转目标同步改为 `Privacy_ScreenCapture`。② **截图历史支持多选**：新增 `screenshot_delete_many(ids)` IPC（复用单删 + 回收站，返回实际删除条数），前端 `removeMany` + 设置页「选择」工具栏（全选 / 取消全选 / 批量删除），删除项一律进系统回收站。**IPC 总数 81→82**（screenshot/ 14→15）。**发布落点**：tag / commit `9ca1e62`（轻量 tag `v0.9.1`）；CI run `35329358723` 三平台全 success；GitHub Release `391350602`（**6 资产 / 240.5 MiB**：exe 27.17 / dmg 26.83 / app.tar.gz 25.57 / deb 27.12 / rpm 27.13 / AppImage 106.71 MiB）；Gitee Release `1151864`（**5 附件 / 133.8 MiB**，AppImage 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供）；Gitee 全仓附件配额 765.6 / 1024 MiB。 |
| **v0.9.0** | 2026-09-18 | ✨ 功能版 | **取字增强引擎（PaddleOCR-ONNX 本地两段式 OCR）**：det 把短边 <736px 图先放大再检测，小字/深色底 8/8 全对；设置页「取字引擎」标准/增强双选；新增 `ocr_engine_info` IPC（总数 80→**81**）。**macOS「标准」引擎 = 系统 Vision**（`VNRecognizeTextRequest`，Accurate + 语言校正，零下载、断网可用）。修复：桌宠拖拽期冻结皮肤动画（与悬浮窗同机制）、菜单↔设置页「隐藏桌宠」语义统一；**macOS / Linux 取字完全不可用（P0×3：运行库落盘路径返回目录而非文件名 → 永远落不了盘；下载超时 20s 过短；默认引擎/配置归一化不感知平台）**、macOS「取字引擎」两个选项都点不了的死锁（判据改为只看随包模型）。**资源分发分平台**：Windows 运行库+模型随包；macOS / Linux 模型随包、运行库首次使用时后台静默下载（源 GitHub Release `ocr-runtime` → Gitee 镜像，`SD_OCR_DOWNLOAD_BASE` 可覆盖，带 SHA256 校验）。⚠️ **本版为同名 tag 重切版**：首发版（`4b642ab`）对 macOS / Linux 取字不可用，修复后重切（见 §4.1）。**重切版落点**：tag / commit `39a7810`；GitHub Release `391264105`（6 资产 / 240.5 MiB）；Gitee Release `1151533`（5 附件 / 133.8 MiB，AppImage 111.9 MB 超 Gitee 单文件 100 MB 上限，仅 GitHub 提供） |
| **v0.8.2** | 2026-09-17 | 🩹 修复版 | 浮窗截图按钮（可见条件 = 截图开启 && 浮窗开启，1Hz 配置轮询，**零新增 IPC**）；桌宠右键菜单 ↔ 设置页状态同步 |
| **v0.8.0** | 2026-09-16 | ✨ 功能版 | **屏幕截图（新功能）**：全局快捷键 `CmdOrCtrl+Shift+A` 唤起遮罩式全屏选区，仿 QQ 浮动工具栏（保存 / 全屏 / 圆角 / 阴影 / 确认 / 取消），**截图默认进剪贴板**，本地历史 FIFO（超限移入回收站）；新增 `screenshot/` 模块、`capture` 窗口、`screenshots` 表、10 个 IPC 命令。**桌宠点击穿透修复（P0）**：整窗开关改为 32×32 alpha 命中网格 + 全局光标轮询（`pet/hit_mask.rs`）。**macOS 前台全屏真识别**（`CGWindowListCopyWindowInfo` + `CGDisplayBounds`）。依赖 `windows` 0.58→0.62，新增 `xcap` / `arboard` / `image` / `tauri-plugin-global-shortcut` |
| **v0.7.11** | 2026-09-14 | 🚀 正式版 | 三端统一悬浮指标条（macOS 菜单栏文字指标整体移除）+ 托盘快捷项改「启用状态栏」总开关并与设置页双向同步 + 死代码清理（约 140 行 + 单测） |
| **v0.7.10** | 2026-09-13 | 🩹 修复版 | 首屏竞态重试（P1，`invoke` 层对「state not managed」瞬态错误指数退避最多 6 次）+ 设备名稳定显示 |
| **v0.7.9** | 2026-09-13 | 🩹 修复版 | macOS 托盘左键单击「只闪一下」修复（P0）+ 深色模式分段控件选中项可见修复（P1）+ Windows 设备名诊断加固 |
| **v0.7.8** | 2026-09-11 | 🩹 修复版 | macOS CPU / 内存恒 0% 连环修复（P0，改用 Mach `host_statistics` / `sysctlbyname`）+ Windows / Linux 托盘回归纯品牌图 + Windows 安装「写入错误」NSIS 钩子修复（P0） |
| **v0.7.7** | 2026-09-10 | 🩹 修复版 | macOS 闪退修复（P0，`statfs` 栈越界写）+ Windows 首启闪命令框修复 + Win/Linux 补齐内存与磁盘指标 + 浮窗数值漏乘 100 修正 + panic 兜底钩子 |
| **v0.7.6** | 2026-09-10 | 🚀 正式版 | 状态栏指标体系跨平台落地：悬浮指标条 + 托盘画字 + 托盘右键快捷菜单 + 设置页状态栏卡片；新增 `float_window` / `fullscreen` / `tray_icon` / `network` 模块与 `get/set_status_bar_config` |
| **v0.7.5** | 2026-08-23 | 🚀 正式版 | macOS 状态栏系统指标（CPU / 内存 / 磁盘），`MetricsSampler` 1s 采样、磁盘 30s 缓存，变化 <1% 不重绘托盘；新增 `get/set_system_metrics_enabled`、`get_system_metrics`。Win/Linux 隐藏该功能 |
| **v0.7.4** | 2026-08-18 | 🚀 正式版 | 日历月视图 + 本月统计概括；桌宠喂食系统修复（饱食度随喂食 / 衰减变化 + 反馈动画）；桌面频繁抖动修复；中英双语同步 |
| **v0.7.3** | 2026-08-13 | 🚀 正式版 | macOS 日志/导出修复 + 桌宠开关同步 + macOS 拖拽跟手 + DMG 门禁脚本正式生效 |
| **v0.7.2** | 2026-08-09 | 旧版 | 本地自动备份 + macOS 门禁修复 + 设备 ID 稳定化 |
| **v0.7.1** | 2026-08-08 | 旧版 | v0.7.0 的修复重发：补齐缺失入库的桌宠皮肤源码资产 |
| **v0.7.0** | 2026-08-08 | 旧版 | 整合 0.6.2 全部 Beta 修复 + 新功能 |
| v0.6.2-36 | 2026-08-08 | 旧版 | 蜘蛛侠体验细化 |
| v0.6.2-beta.1 | 2026-07-24 | 旧版 | 解耦皮肤系统 + Pop Mart 3D 潮玩桌宠 |
| v0.5.0 | 2026-07-14 | 旧版 | 多语言国际化（i18n） |
| v0.4.1 | 2026-07-09 | 旧版 | 修复采样循环死锁、macOS 权限 API bug 等 11 项 |
| v0.4.0 | — | ⚠️ 不推荐 | 已知严重 bug：采样循环 `block_on` 嵌套导致时间不统计 |
| v0.3.1 | 2026-07-08 | 旧版 | UI/UX 优化 |
| v0.3.0 | 2026-07-08 | 旧版 | 首版公开 |

---

## 8. 回滚

| 场景 | 处理 |
|------|------|
| CI 构建失败 | 删除远端 tag 与 Release，本地修好后**升 patch 重发**（不复用版本号）：`git tag -d vX.Y.Z && git push origin :refs/tags/vX.Y.Z` |
| 已发出但有严重 bug | 升 patch 修复重发，并在新 Release 顶部标注「建议 vX.Y.Z 用户立即升级」 |
| 误发预发布为正式版 | GitHub Release 页面勾选 `pre-release` 更正 |

---

## 9. 红线

1. **构建成功 ≠ 可发布**：必须等用户明确指令才能 `push` / `tag` / `release`。
2. **不得自动改写 `releaseBody`**：每次发版由维护者按 §5 模板填写。
3. **不得复用版本号**：一旦打过正式 tag，该版本号作废。
4. **不得把 `release/`、`output/`、`scripts/`、`.env` 提交入库**（已在 .gitignore 排除）。

---

## 附：macOS 签名与公证改造清单（未实施）

> 本节是**待采购**事项的落地清单，不是当前流程的一部分。放在文档末尾，`§1 ~ §9` 的既有流程完全不变。
> 来源：`MACOS-UX-REVIEW-2026-10-26.md` §1.5（P2 根治项）。

### A.1 现状与后果

| 项 | 现值 | 位置 |
|---|---|---|
| `bundle.macOS` | 只有 `{"minimumSystemVersion": "12.0"}` | `src-tauri/tauri.conf.json:121-123` |
| `signingIdentity` | **未设置** | 同上 |
| `hardenedRuntime` | **未设置**（Tauri 默认 `false`） | 同上 |
| `entitlements` | **无文件** | 同上 |
| `build.yml` 的 `APPLE_*` | **零命中** | `.github/workflows/build.yml` |

**签名实际状态：ad-hoc（`codesign -s -`）**。Tauri 在没有 `signingIdentity` 时对 macOS 产物做 ad-hoc 签名，只保证「二进制可执行」，不保证「身份稳定」。

**这一条是所有「权限反复」问题的物理成因**：

1. ad-hoc 签名的 **cdhash 由产物字节算出**，每次构建字节都不同 → cdhash 每次都变；
2. macOS 的 TCC（授权数据库）按「bundle 路径 + 签名指纹」记账，**指纹变了系统就当成了一个新应用**；
3. 于是升级后：系统设置里那两条开关**仍然显示为「开」**（那是上一个版本的记录），但新进程实际拿不到授权；
4. 用户看到的是「升级完就要重新授权一次」，而且重新勾选开关也常常无效（旧记录还在，清不掉），只能靠 `tccutil reset`。

→ 短期只能靠「重置并重启」按钮（v0.9.3 起）+ 权限中心卡片（v1.2.10 起）让用户自救；**根治必须换稳定签名**。

### A.2 需要采购什么

| 项 | 说明 | 费用 |
|---|---|---|
| **Apple Developer Program**（个人 / 组织） | 提供 **Developer ID Application** 证书，用于对 `.app` / `.dmg` 做稳定的发行版签名 | **US$99 / 年** |

拿到证书后需在构建机上建立 `Developer ID Application: <姓名或公司> (<TEAMID>)` 身份，并导出为 `.p12`（CI 用）。

### A.3 需要改的文件与字段

#### ① `src-tauri/tauri.conf.json` → `bundle.macOS`

```jsonc
"macOS": {
  "minimumSystemVersion": "12.0",
  // 证书的 Common Name（不含 "Developer ID Application:" 前缀也可，
  // 但写全名更稳 —— 构建机上可能同时装着多个身份）
  "signingIdentity": "Developer ID Application: Your Name (TEAMID)",
  // 公证流程的硬性前提：开启加固运行时。Tauri 默认 false，必须显式打开。
  "hardenedRuntime": true
  // 不写 entitlements = 不注入 entitlements 文件，走 hardened runtime 默认基线。
  // 当前 A.4 结论是「一项都不需要」，所以这里**保持不写**。
  // 只有当 A.4 的例外条款被触发（将来引入 CGEventTap）时，才补：
  //   "entitlements": "entitlements.plist"
  // 注意：写 "entitlements": null 与「不写这个键」语义等价，但前者容易让人
  // 以为「必须配一个文件、只是暂时置空」，实践中已多次被误读 → 一律不写。
}
```

#### ② `.github/workflows/build.yml`

在 macOS 的构建步骤前注入环境变量（Tauri CLI 会自动读取，无需改命令）：

| 变量 | 内容 |
|---|---|
| `APPLE_CERTIFICATE` | `.p12` 的 **base64**（`base64 -i cert.p12 \| pbcopy`），存进 GitHub Secrets |
| `APPLE_CERTIFICATE_PASSWORD` | 导出 `.p12` 时设的密码 |
| `APPLE_SIGNING_IDENTITY` | 与 ① 的 `signingIdentity` 同值（`Developer ID Application: ...`） |
| `APPLE_ID` | Apple ID 邮箱（公证提交账号） |
| `APPLE_PASSWORD` | **App 专用密码**（appleid.apple.com 生成，不是账号登录密码） |
| `APPLE_TEAM_ID` | 10 位 Team ID（developer.apple.com → Membership 可见） |

> ⚠️ 这 6 个值**全部走 GitHub Secrets**，不得写进仓库。`build.yml` 里只写 `${{ secrets.XXX }}`。
> ⚠️ 三份 `releaseBody`（§3.1）与本改造无关，**不要**顺手改。

### A.4 entitlements 需要哪些

**结论：当前代码一行 entitlement 都不需要。**

| 功能 | 是否需要 entitlement | 依据 |
|---|---|---|
| 屏幕录制（截图 / 窗口标题） | **不需要** | TCC 授权由系统弹框授予，与 entitlements 无关 |
| 辅助功能（空闲判断） | **不需要** | 全仓 `AXUIElement` / `AXObserver` / `CGEventTapCreate` **零命中**；空闲检测用 `CGEventSourceSecondsSinceLastEventType`，该 API 不受 TCC 管 |
| 网络（检查更新） | 不需要 | 非沙盒应用无网络 entitlement |
| 读写用户目录 | 不需要 | 非沙盒应用 |

**唯一的例外（未来）**：若将来要做全局鼠标/键盘监听（`CGEventTapCreate`），则需要
`com.apple.security.accessibility`。当前**没有**这条代码路径，不要提前加 —— 加了会让用户在
系统设置里看到并不需要的权限项。

→ 因此 `tauri.conf.json` 的 `bundle.macOS` **不写 `entitlements` 键**（不写 = 不注入），
只靠 `hardenedRuntime: true` 的默认基线。若日后触发上面的例外，再新建 `entitlements.plist`
并把键指向它 —— 届时也必须同步更新本节的结论表。

### A.5 验证方法

签名完成后，在**构建产物所在的 Mac 上**依次执行：

```bash
# ① 签名链完整且是 Developer ID（输出里应有 "Authority: Developer ID Application: ..."）
codesign -dv --verbose=4 "ScreenTime Pro.app"

# ② 加固运行时已开（输出里应有 "flags=0x10000(runtime)"）
codesign -d --verbose=2 "ScreenTime Pro.app" 2>&1 | grep flags

# ③ 公证票据已 stapled（spctl 应返回 "accepted / source=Notarized Developer ID"）
spctl -a -vv "ScreenTime Pro.app"

# ④ 票据能被 stapler 找到（输出 "The validate action worked!"）
xcrun stapler validate "ScreenTime Pro.app"

# ⑤ DMG 也要单独验（用户双击的是 DMG；文件名按实际产物替换）
spctl -a -vv -t open --context context:primary-signature "ScreenTime.Pro_<version>_aarch64.dmg"
```

**CI 里公证提交的形态**（Tauri 在检测到 `APPLE_ID` + `APPLE_PASSWORD` + `APPLE_TEAM_ID` 时会自动调用 `notarytool`）：

```bash
xcrun notarytool submit "ScreenTime Pro.dmg" \
  --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID" \
  --wait          # 人工核对时去掉 --wait 拿 submission id 后查
xcrun notarytool log <submission-id> --apple-id ... # 失败时看具体拒绝原因
```

**最终验收标准（用户视角）**：

1. 双击 DMG 里的 `.app`，**不再**出现「Apple 无法验证此 App 是否包含恶意软件」；
2. 升级 v1.2.10 → v1.2.11 后，系统设置里的屏幕录制开关**保持有效**（不需要重新授权）；
3. `README.md` 里那段「必须执行 `修复门禁.command` / `xattr -dr com.apple.quarantine`」可以删除（连同 DMG 里的脚本，但脚本删除属于发版物料改动，另开一项）。

### A.6 风险与回滚

| 风险 | 影响 | 处置 |
|---|---|---|
| 证书泄露 | 他人可冒名签名本应用 | 证书只存 GitHub Secrets；`.p12` 不落本地仓库；泄露后立即在 developer.apple.com **Revoke** 并换新证书重发一版 |
| 公证超时 / 卡在 `In Progress` | CI 卡住不发版 | `notarytool` 单次通常数分钟；CI 里给公证步骤加 30 分钟超时，超时判失败并**不发版**（不要发未公证的包） |
| 加固运行时导致运行时崩溃 | 某些 JIT / 动态库加载被拦 | 本项目无 JIT；若真崩溃，先把 `hardenedRuntime: false` **临时**回滚（代价是公证失效、退回 ad-hoc 现状），并在日志里定位被拦的库 |
| 首次公证后在**旧 macOS（12.0）** 上行为差异 | 老系统对 hardened runtime 更严格 | `minimumSystemVersion` 已是 12.0；发版前在 12.x 真机跑一次截图 + 取字 + 权限流 |
| 用户仍从**旧版本**升级 | 旧 ad-hoc 版本的 TCC 脏记录还在 | 首次带签名的版本仍需一次「重置并重启」（`tccutil reset ScreenCapture com.screentime.pro`），之后不再复发 —— Release 正文要写明「本版是最后一次需要重新授权」 |

**回滚**：把 `tauri.conf.json` 的 `signingIdentity` / `hardenedRuntime` 两行删掉、`build.yml` 的 6 个 `APPLE_*` 环境变量注释掉，即回到当前 ad-hoc 状态。无需改任何业务代码 —— 签名是纯构建期配置。

### A.7 改造后的发版流程增量

在 §4「发布步骤」之外，只多两步（其余不变）：

1. **发版前**：确认 `APPLE_*` 六个 Secrets 都在（`gh secret list`）；
2. **CI 通过后**：额外核对 A.5 的 ①③④ 三条输出，任一不满足则**视为构建失败**，按 §8 回滚（删 tag + Release，升 patch 重发）。
