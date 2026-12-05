# ScreenTime Pro — 发布规范（RELEASE）

<!--
文档说明（2026-12-01 @v1.2.15 精简）：
  - 本文是**发版操作规范**（版本同步点 / 检查清单 / 发布步骤 / NOTES 模板 / 回滚 / 红线）。
  - 逐版发布细节不在本文维护：对外看 GitHub Releases，本地留底看 `CHANGELOG.md`；
    原逐版修改历史与 §7 详版状态表完整留底于 `bak/doc-slim-20261201/RELEASE.md`。
  - 改本文前先备份到 `bak/`（见 `bak/MANIFEST.md`）。
  - 文档无 SemVer 版本号，版本声明跟随 `src-tauri/tauri.conf.json`。
-->

> 目的：定义 **版本号从哪来、发版前改哪些地方、CI 怎么跑、出问题怎么回滚**。
> 与 README 区别：README 是用户面（去哪下载、每个版本有什么），本文件是维护者面（怎么发出去）。
> 最后更新：2026-12-05（**当前版本号 v1.2.16，同步点已就位、tag 待推**：本机无 git/npm，
> commit + tag + push 需在有 git 的终端执行（§4）；CI 三平台构建 + vue-tsc/vite 由 tag push 触发把关。
> 上一版 v1.2.15 已于 2026-12-01 发布，tag 落在 `6221ca0`，发版 run `46610855089`
> （attempt 2 全绿，10 资产 + `latest.json`；attempt 1 因 NSIS 依赖 CDN 618 使 windows 失败）；
> 再上一版 v1.2.14 发布于 2026-11-30，tag `4ad29a4`。
> v1.2.16 = 统计口径集中修复（「今日按键」累计值错配 / 24 小时图 UTC 偏移 / 范围窗口统一本地日历 /
> 趋势边界按瞬间比较）+ 采样循环墙钟跳变检测（合盖休眠不再计入使用）+ Windows 浮窗 ping 黑框修复
> （含 Linux 两处 proc::hidden 补齐）+ 备份导入事务化 + regex 规则大小写不敏感 +
> **迁移 v1**（`PRAGMA user_version` 版本化机制上线，DROP 死表 `daily_summaries` 与冗余索引 `idx_apps_proc`，
> 老库启动自动升级、数据无损）；
> 当前工作区 IPC **99**（本轮未动命令，净 0）。
> ✅ **三份 `releaseBody` 已于 2026-12-05 改写为 v1.2.16 口径**（逐字节相同，1612 字节 / 16 行，SHA256 见 §3.1）。
> ⚠️ 下面「本版内容分两块」那段讲的是 **v1.2.11**（历史留档）；v1.2.16 的完整变更见 §7 表首行与 CHANGELOG。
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

当前 `Cargo.toml` 是 `version = "0.1.0"`，与 `tauri.conf.json` 的 `1.2.16` 长期脱节。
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

**当前仓库的三份 `releaseBody` 已是 v1.2.16 的文案**（v0.7.6 起每版发版时同步改写），
与 `tauri.conf.json` 的 `1.2.16` **已对齐**。三份**逐字节相同**（实测各 **1612 字节 / 16 行**，
SHA256 `b50c6378df5779083da0d6cad498ea40da5168317a6e2637db5fa9e5f4c82e11`，2026-12-05 实测）。
校验三份一致性可用「缩进块扫描」而非正则：
取 `releaseBody: |` 的基准缩进，正文缩进为基准 +2，遇到首个非空且缩进 ≤ 基准的行即视为块结束。
（历史上用正则 `releaseBody: \|\n(.*?)(?=\n      - name:)` 抽取，会吞掉后续兄弟键，
症状是三份「长度分别为 3757/3757/3758」且差异恰好落在 `release: true` vs `release: false`。）
v1.2.16 的 body 结构沿用精简口径：标题行 → 一句本版主题（统计口径集中修复 + 合盖休眠不计入）→
六项主要更新（今日按键口径 / 24 小时图墙钟分桶 / 窗口统一本地日历 / 趋势边界按瞬间 /
墙钟跳变检测 / 浮窗黑框 + 导入事务 + 迁移 v1）→ 一句验证（**151 项测试** + Clippy，
vue-tsc/vite 由 CI 把关，IPC 与数据格式不变）→ 一句实机边界（合盖唤醒、跨时区合并、Windows 无黑框、Linux）。
上一版 v1.2.15 的 body 为：标题行 → 一句本版主题（macOS 监听权限死路 + 键盘渲染与查看）→
六项主要更新（探针 tap 登记进「输入监控」/ 权限中心新增行与假开关 / 提示去内部标记串 / 柱图按需重绘 /
实时闪烁与按天选期 / 小键盘键位纠正与截图卡 Tooltip）→ 一句验证（**145 项测试** + Clippy + vue-tsc + vite）→
一句实机边界（macOS 弹框与列表登记、小键盘点位、真人打字、Linux X11），
共 16 行 / 1426 字节（SHA256 `dadb28e650a255bc07815367d9d9d602d6051fc1e9cfa9a4bdd94f2a31cfc78e`；
线上 Release `v1.2.15` 正文实测 536 字符，确认发版用的是本版文案而非上一版遗留）。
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

> 用户面逐版完整说明见 [GitHub Releases](https://github.com/Slk90s/screentime-pro/releases)（含每版根因与验证证据）；
> 本地详细留底见 `CHANGELOG.md`（不入库）。本表只作**发布状态一句话留底**。

| 版本 | 发布时间 | 状态 | 一句话说明 |
|------|----------|------|-----------|
| **v1.2.16** | 2026-12-05 | 🚧 待推 tag | 修复：今日按键口径 / 24h 图 UTC 偏移 / 跨时区窗口 / 趋势边界 / 合盖休眠计入 / 浮窗 ping 黑框；收口：导入事务 + regex 大小写 + 迁移 v1 清死表 |
| **v1.2.15** | 2026-12-01 | ✅ 已发布 | 修复：macOS 输入监听权限链路 + 键盘柱图去每秒重绘；新增：热力图实时闪烁与按天选期 + 截图卡文案收进 Tooltip |
| **v1.2.14** | 2026-11-30 | ✅ 已发布 | 新增：键盘输入统计 + 趋势按周/月选期 + 分类规则迁入设置 + 玻璃去灰与文案收进 Tooltip |
| **v1.2.13** | 2026-11-09 | ✅ 已发布 | 新增：桌宠状态 SQLite + 多盘 + 全屏多显示器 + 拖拽/截图/设置稳定性与工程清零 |
| **v1.2.12** | 2026-10-30 | ✅ 已发布 | 修复：桌宠拖拽不跟手 / 重启后桌宠不出现 / 窗口可被留在屏外 + 磁盘占用口径三端统一 |
| **v1.2.11** | 2026-10-29 | 已并入 v1.2.12 发布（未单独发版） | 新增：应用内自动升级（Windows / Linux AppImage）+ 修复：macOS 截图后崩溃（P0）/ 首次截图半屏（P0）/ 锁屏计入时长 / 分类失败被永久缓存 |
| **v1.2.10** | 2026-10-26 | 🐞 修复版 | 修复：macOS 交互体验六项（浮窗浅色反色 / 高度单一源 / 菜单栏 template 图 / 更新检测 / 权限弹窗 / 材质层泄漏）+ 新增权限中心 |
| **v1.2.8** | 2026-10-26 | 🐞 修复版 | 修复：macOS 悬浮窗玻璃材质右端外溢 + 双弧；玻璃配色按「有无真系统模糊」分档 |
| **v1.2.7** | 2026-10-23 | 🐞 累积修复版 | 累积修复版：v1.2.3 ~ v1.2.6 四版合并发布 |
| **v1.2.4** | 2026-10-22 | 已并入 v1.2.7 合并发布 | 新增：启动时自动检查更新 + 首页可关闭提示横条 |
| **v1.2.3** | 2026-10-21 | 已并入 v1.2.7 合并发布 | 修复：macOS 设置面板图标乱码 + 液态玻璃浮窗对比度不达标 |
| **v1.2.2** | 2026-10-21 | ✨+🐞 液态玻璃 + 五项修复 + 三项功能精简 | 修复：macOS 状态灯死阈值 + Dock 图标留白 + 截图遮罩层级；新增：悬浮窗液态玻璃 |
| **v1.2.1** | 2026-10-20 | 🐞 修复版 | 修复：状态栏离屏 + 自家浮窗被录制 + macOS 灯不变色 |
| **v1.2.0** | 2026-10-18 | ✨ 功能增强版 | 功能增强：多屏截图 + 浮窗负载状态灯 + 代码体检清理 |
| **v1.1.1** | 2026-10-17 | 🐞 修复版 | 修复：macOS 截图「小窗口快照」+ 移除滑动截长图 |
| **v1.1.0** | 2026-10-13 | 已发布 | 功能增强：重复区域截图 + 延时截图 + 长图置信分级 |
| **v1.0.0** | 2026-09-29 | 🎉 首个正式版（滑动截长图） | 新功能：滑动截长图 |
| **v0.9.7** | 2026-09-22 | 🐞 四缺陷修复版 | 四缺陷修复：应用名重复 / Item-0 / 截图重入 / 历史单选 |
| **v0.9.6** | 2026-09-22 | 🐞 弹窗交互修复版 | 弹窗交互修复：「确定」关不掉 + 标题缺版本号 |
| **v0.9.5** | 2026-09-22 | 🔧 Windows 升级卸载修复版 | Windows 升级卸载修复：根除「无法卸载!」 |
| **v0.9.4** | 2026-09-20 | 🟣 macOS 截图体验重做版（二次重切） | macOS 截图授权 UX 重做 + ScreenCaptureKit 引擎 |
| **v0.9.3** | 2026-09-20 | 🔴 macOS 截图修复版 | macOS 截图授权修复 / 一键重置权限 |
| **v0.9.2** | 2026-09-20 | 🔍 可追溯性版 | 日志可追溯性 / 截图失败全局提示 / 内存·状态修复 |
| **v0.9.0** | 2026-09-18 | ✨ 功能版 | 取字增强引擎（PaddleOCR-ONNX）+ macOS 系统 Vision |
| **v0.8.2** | 2026-09-17 | 🩹 修复版 | 浮窗截图按钮（可见条件 = 截图开启 && 浮窗开启，1Hz 配置轮询，**零新增 IPC**）；桌宠右键菜单 ↔ 设置页状态同步 |
| **v0.8.1** | 2026-09-17 | ✨ 功能版 | 截图取字（本地离线 OCR）+ 打码工具去重 |
| **v0.8.0** | 2026-09-16 | ✨ 功能版 | 屏幕截图 / 桌宠点击穿透 / macOS 全屏隐藏 |
| **v0.7.11** | 2026-09-14 | 🚀 正式版 | 三端统一悬浮指标条（macOS 菜单栏文字指标整体移除）+ 托盘快捷项改「启用状态栏」总开关并与设置页双向同步 + 死代码清理（约 140 行 + 单测） |
| **v0.7.10** | 2026-09-13 | 🩹 修复版 | 首屏竞态重试（P1，`invoke` 层对「state not managed」瞬态错误指数退避最多 6 次）+ 设备名稳定显示 |
| **v0.7.9** | 2026-09-13 | 🩹 修复版 | macOS 托盘左键单击「只闪一下」修复（P0）+ 深色模式分段控件选中项可见修复（P1）+ Windows 设备名诊断加固 |
| **v0.7.8** | 2026-09-11 | 🩹 修复版 | macOS CPU / 内存恒 0% 连环修复（P0，改用 Mach `host_statistics` / `sysctlbyname`）+ Windows / Linux 托盘回归纯品牌图 + Windows 安装「写入错误」NSIS 钩子修复（P0） |
| **v0.7.7** | 2026-09-10 | 🩹 修复版 | macOS 闪退修复（P0，`statfs` 栈越界写）+ Windows 首启闪命令框修复 + Win/Linux 补齐内存与磁盘指标 + 浮窗数值漏乘 100 修正 + panic 兜底钩子 |
| **v0.7.6** | 2026-09-10 | 🚀 正式版 | 状态栏指标体系跨平台落地：悬浮指标条 + 托盘画字 + 托盘右键快捷菜单 + 设置页状态栏卡片；新增 `float_window` / `fullscreen` / `tray_icon` / `network` 模块与 `get/set_status_bar_config` |
| **v0.7.5** | 2026-08-23 | 🚀 正式版 | macOS 状态栏系统指标（CPU / 内存 / 磁盘），`MetricsSampler` 1s 采样、磁盘 30s 缓存，变化 <1% 不重绘托盘；新增 `get/set_system_metrics_enabled`、`get_system_metrics`。Win/Linux 隐藏该功能 |
| **v0.7.3** | 2026-08-13 | 🚀 正式版 | macOS 日志/导出修复 + 桌宠开关同步 + macOS 拖拽跟手 + DMG 门禁脚本正式生效 |
| **v0.7.2** | 2026-08-09 | 旧版 | 本地自动备份 + macOS 门禁修复 + 设备 ID 稳定化 |
| **v0.7.1** | 2026-08-08 | 旧版 | v0.7.0 的修复重发：补齐缺失入库的桌宠皮肤源码资产 |
| **v0.7.0** | 2026-08-08 | 旧版 | 整合 0.6.2 全部 Beta 修复 + 新功能 |
| **v0.6.2-36** | 2026-08-08 | 旧版 | 蜘蛛侠体验细化 |
| **v0.6.2-beta.1** | 2026-07-24 | 旧版 | 解耦皮肤系统 + Pop Mart 3D 潮玩桌宠 |
| **v0.5.0** | 2026-07-14 | 旧版 | 多语言国际化（i18n） |
| **v0.4.1** | 2026-07-09 | 旧版 | 修复采样循环死锁、macOS 权限 API bug 等 11 项 |
| **v0.4.0** | — | ⚠️ 不推荐 | 已知严重 bug：采样循环 `block_on` 嵌套导致时间不统计 |
| **v0.3.1** | 2026-07-08 | 旧版 | UI/UX 优化 |
| **v0.3.0** | 2026-07-08 | 旧版 | 首版公开 |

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
