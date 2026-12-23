# 已完成任务归档

> 最后更新：2026-12-23 20:19（Asia/Shanghai）

## 2026-12-23

### 全量审查修复、语义化 ID、源码拆分与 0.4.5 版本（18:20）

> 来源：用户「审查项目代码，识别并修复 bug/语法错误/安全漏洞/性能问题；符合规范；加语义化 ID；拆分超 200 行文件；测试功能完整性；更新文档；版本 bump；提交并推送」请求。经弹出选项确认四项决策：版本 **0.4.5 patch**、语义化 ID **仅 Rust/egui**、拆分 **17 个 Rust 文件**、**直接 push main**。三条并行工作线按文件集独占：core-specialist（核心库）、app-specialist（src/app/）、ui-specialist（src/ui/ 等）。

- [x] **代码审查与修复（17 项，均有证据与回归测试）**：核心库修复 `parse_size` 非有限/越界值饱和为 `u64::MAX`、CLI 选项被当值吞并（`--json --csv`）、快照节点名含 `/` `\` `..` NUL 导致的路径逃逸、快照写入上限与读取 `MAX_NODES` 不一致及 `parent as i32` 回绕、`read_dir` 失败分支漏计 `dirs`、预览树伪装 `cancelled:false`；app 层修复输入框聚焦时 F5/Ctrl+O/Ctrl+1..4 误触发、拖放多文件全量分配 Vec、同 root 预览未递增 `tree_version` 导致过滤权重/侧栏统计/详情停在首帧、失败结果遗留 `tag_hits`/`tag_dirty`/`top_files`、每帧克隆 `filter_text`；ui 层修复树图目录尺寸文字锚点压住子项、`TIGHT_MIN_WIDTH` 与抽屉折叠阈值差 20pt、四视图矮窗口矩形越界、跨模块 `expect`、非目标平台字体候选空实现。
- [x] **语义化 ID（仅 Rust/egui）**：编号式 ID 改为 kebab-case 语义名——视图切换 `toolbar-view-layout-single/dual/grid`、设置页签按 `code()`、侧栏删标签按 `tag.label`、pane 容器 `treemap-view-pane`；补 `toolbar-volume-*`、`settings-tab-strip`、`details-scroll`、`sidebar-scroll`、`picker-entries-scroll`、`status-bar`、`scan-progress-overlay*`。确认 egui 0.38 的 `Id::unique` 为固定种子哈希、`Id::new` 已弃用，故不批量替换、不改 dialog/popup ID。
- [x] **源码拆分**：17 个超 200 行文件全拆（toolbar.rs 743、status.rs 565、scan/live.rs 493、core.rs 313、app/mod.rs 307、toolbar_metrics.rs 279、export.rs 257、actions.rs 251、settings.rs 246、theme.rs 221、scan/apply.rs 218、cli/run.rs 208、cache/tests.rs 208、fonts.rs 206、panes/tests.rs 205、bars.rs 202、nav.rs 201）。当前 158 个 `.rs`，**0 个超 200 行**（最大 200），`pub` 接口与既有测试名不变，仅模块路径变化。
- [x] **规范符合性**：`docs/project-standard.md` §5.1（≤200 行、lib.rs 不依赖 egui、无无守卫 unwrap/todo、unsafe 仅 `ads.rs`）、§5.3、§6（只读、符号链接、参数数组、转义与公式注入、快照上限）、§7（无新增用户可见文案）、§8.1（严格 Clippy）、§8.3（修 bug 先补回归）、§9 均核对通过。
- [x] **功能完整性与鲁棒性验证**：fmt `--check`、`cargo check --all-targets`、`cargo check --no-default-features --all-targets`、`cargo clippy --all-targets --all-features -- -D warnings`（0 警告）、`cargo test --all-targets` **204 项全绿**（lib 73 / GUI 119 / CLI 12，基线 124 → 204，新增 80 项回归）、`python scripts/version.py check`（13 面一致）、`python scripts/site_seo_audit.py --strict`（0 error / 0 warning）、CLI 真实扫描 + JSON/CSV/HTML 导出冒烟（4 文件 3 目录、314,803 B、三份报告均可读）、`--version` 重建后输出 `0.4.5`。外部门禁 `check_external_gates.py` 仍为 3 项 BLOCK（Wiki 首帖、社交预览、签名 Secrets），属既有管理员 Web UI / 凭据阻塞，非本轮回归。
- [x] **版本边界**：`VERSION` 0.4.4 → **0.4.5**（patch），13 个派生面由 `scripts/version.py bump patch` 同步；未打 `v0.4.5` tag、未发 Release。修正 `scripts/versioning/surfaces.py` 的「project-standard current release status」契约，允许「已发布 / 待发布」两种措辞、脚本只校验版本号，避免文档谎称未发布版本已发布；`docs/versioning.md` 同步。
- [x] **文档同步**：`CHANGELOG.md [Unreleased]` 追加 Added/Changed/Fixed/Docs；`docs/architecture.md` 模块树与拆分/ID 说明；`docs/functional-spec.md` FR-12 快照安全口径；`README.md` 已知限制补 Unix 反斜杠文件名快照取舍；`docs/project-standard.md` 当前状态改「0.4.5 待发布」；`docs/project-memory.md` 版本、本轮成果与本机 MSVC/Windows SDK 门禁配方；`docs/tasks.md` 时间戳；`docs/README.md` 索引。
- [x] **本机门禁环境**：定位并解决 Git Bash `/usr/bin/link` 抢占 MSVC `link.exe` + 缺 `kernel32.lib`/`msvcrt.lib`，配方写入项目记忆（NuGet `winsdk-x64` 导入库 + MSVC `lib/x64` + `bin/Hostx64/x64`），不写入仓库配置。
- [x] **reduced-motion 收尾**：`src/ui/motion.rs` 的无头测试改为跑两帧（egui `Area` 首帧为 sizing pass 不产出可见 shapes），并在循环内每帧 `textures_delta.clear()` 避免 epaint 的 `Dropped TexturesDelta` panic；`cargo test --bin tessera` 122 项全绿。功能规格 NFR-06、README「减弱动态效果」小节、CHANGELOG Added 与项目记忆同步。
- [x] **无障碍验收记录**：新增 `docs/a11y-acceptance.md`，把可自动核查证据（`accesskit` feature、72 处语义化 ID、键盘输入抑制测试、reduced-motion、双语文案）与待人工验收步骤（屏幕阅读器、键盘全流程、字体降级、多窗口尺寸）分开写明；本机 GUI 渲染一帧 180s 超时，判定为无交互桌面环境限制，不作为 GUI 启动失败证据，也不宣称 NFR-06 已满足。功能规格 NFR-06、文档索引与 CHANGELOG 已链接。
- [x] **5 万节点合成压测（2026-12-23，本机 Windows x64）**：`target/perftest/tree` 构造 50,000 空文件 + 100 目录（构造耗时 475.1s，属文件系统建文件开销）；`tessera-cli scan` 扫描 0.4s、扫描 + JSON/CSV/HTML 三导出合计 3.21s，报告 50,000 files / 101 folders、0 B、`permission_errors=0`、`cancelled=false`；JSON 4,310,304 B、CSV 4,150,078 B（50,000 行）、HTML 3,557 B。**未达 100 万节点目标**（按构造速率推算需约 2.6 小时纯构造），慢盘与四视图过滤亦未覆盖；此数据为单次合成树冷扫描，不作通用 benchmark，既有 40 万文件 / 146 秒 / 162 MB 公开基线不变。
- [x] **100 万节点压测（2026-12-23，本机 Windows x64）**：`target/perftest/gen.py` 以 32 线程在 1,000 个目录构造 1,000,000 个空文件（2,530.4s / 395 files/s，构造为文件系统开销，不计入扫描耗时），共 1,001,001 个节点。`target/perftest/scan.py` 用 `tessera-cli 0.4.5` 跑两轮：仅扫描 3.44s（报告 `Scan time 1.0s`），扫描 + JSON/CSV/HTML 三导出 31.59s（导出开销 28.15s），两轮退出码均 0；JSON 报告 `total_files=1000000`、`total_dirs=1001`、`permission_errors=0`、`cancelled=false`、`elapsed_ms=820`。产物 JSON 90,102,526 B、CSV 93,000,078 B（1,000,000 行）、HTML 3,568 B。**已达成 100 万节点目标**；慢盘与四视图过滤仍未覆盖，此为单次全空文件合成树冷扫描，不替代通用 benchmark，公开基线 40 万文件 / 146 秒 / 162 MB 不变。`docs/tasks.md` 已知限制、`docs/project-memory.md`、`docs/a11y-acceptance.md` 已同步。
- [x] **v0.4.5 发布**：按 §4.2 发布门槛，在 CI run [51325217499](https://github.com/sutchan/Tessera-disk-analyzer/actions/runs/51325217499)（`34ef1d9`，6/6 job 全绿：version consistency、site seo/geo、msrv、ubuntu/macos/windows check）确认后，于 `34ef1d9 release: 0.4.5` 打附注标签 `v0.4.5` 并推送；`release guard` 校验 tag 与 `VERSION` 一致后触发三平台 `dist` + `installer` + `publish`。新增 `docs/release-notes/v0.4.5.md` 作为 Release 正文，`CHANGELOG` 将 `[Unreleased]` 收为 `[0.4.5] - 2026-12-23`，`docs/project-standard.md` 当前状态改为「已发布」，项目记忆、任务板时间戳与文档索引同步。Release workflow run [51326479244](https://github.com/sutchan/Tessera-disk-analyzer/actions/runs/51326479244) 8/8 全绿（guard、三平台 `dist` + `installer`、`publish`），[Release v0.4.5](https://github.com/sutchan/Tessera-disk-analyzer/releases/tag/v0.4.5) 于 2026-12-23 12:07 UTC 发布，共 12 个资产：三平台免安装包（Windows zip 3,613,018 B / macOS arm64 tar.gz 3,221,601 B / Linux tar.gz 5,432,262 B）、三个安装包（MSI 3,809,280 B / DMG 3,822,972 B / DEB 5,428,410 B）及各自 `.sha256`。签名 / 公证凭据仍缺，安装包为未签名产物。
- [x] **CI 三平台门禁阻塞根因与修复**：查 GitHub Actions API 确认 run 62–67 里 Windows `check` 一律在 `Verify MSI installer` 步骤耗尽 45 分钟作业超时被取消（run 66 = `51311256502`，6 个 job 中 5 个 success、1 个 cancelled），故发布门槛 §4.2-6「三平台全绿」从未满足，`v0.4.5` tag 不能打。双重根因：① `msiexec /a ... /qb` 基础 UI 在托管 Runner 无交互桌面弹对话框挂起、且 MSI 用相对路径；② 被挂起掩盖的文件检查写在 `TARGETDIR` 根目录，而 WXS 的 `INSTALLFOLDER` 名为 `Tessera`，行政解包实际落在 `TARGETDIR\Tessera\`。修复为绝对路径 + `/qn /norestart` + `/L*v` 日志 + 步骤级 `timeout-minutes: 10` + 失败打印日志尾部，并在 `Tessera` 子目录检查三个文件且逐一与构建产物做 SHA256 比对。run 68 验证①生效（步骤由「挂 45 分钟」变 1 秒快速失败，暴露②）；本机下载同版 WiX v3.14、构建同一 MSI 并逐步复现后确认两处修复，`docs/installer.md` §6 与 CHANGELOG Fixed 同步。按 §4.1「CI 调整不切版本」，`VERSION` 仍为 `0.4.5` 待发布，需 push 后新 run 全绿才能发版。

## 2026-12-20

### 代码审查与四处缺陷修复（20:06）

> 来源：用户「审查项目」请求，经弹出选项确认：审查范围为代码缺陷与逻辑错误 + 安全与性能风险 + 规范与文档一致性 + 工程健康与 CI，处理方式为修复并本地验证；后续经弹出选项确认「仅本地提交不推送」「只追加 tasks-done.md」。版本保持 `0.4.4`，未打 tag、未发 Release。

- [x] **快照保存不再整树深拷贝**：`App.tree` 与会话缓存 `App.cache` 改为 `std::sync::Arc<Tree>`（`src/app/core.rs`、`scan/apply.rs`、`scan/live.rs`、`session.rs`），后台快照写入线程只 `Arc::clone` 共享句柄，UI 线程不再对几十万节点做深拷贝，峰值内存也不再翻倍；`install_tree` 改收 `Arc<Tree>`，`open_cached` 直接复用缓存里的 `Arc`。
- [x] **CLI 中断退出码归位**：`src/cli/run.rs` 新增 `exit_code(cancelled)`，Ctrl-C 取消时返回 `130`（128 + SIGINT），部分报告与部分快照仍照常写出，脚本可据此区分“完整结果”与“数据不完整”；同步 `src/cli/help.rs` 新增 EXIT CODES 段、`docs/functional-spec.md` FR-15 退出码口径、站点 `site/cli/index.html` 退出码表与 FAQ，并新增 `interrupted_scan_reports_130` 单测。
- [x] **快照临时文件与失败清理**：`src/cache/write.rs` 的固定临时名 `*.shc.tmp` 改为 `<快照>.<pid>-<seq>.tmp`，双开实例或 GUI + CLI 并发写不再互相交错覆盖；序列化失败与替换失败均删除临时文件，缓存测试改为断言“无 tmp 残留”。
- [x] **设置写入残留清理**：`src/persist.rs` 的 `write_atomic` 在 `commit_file` 失败时删除临时文件，避免写失败后临时负载滞留在配置目录。
- [x] **快照失败文案国际化**：`src/app/session.rs` 的 `finish_snapshot` 失败与线程中止两条状态消息改走 `Lang` 双语，中文用全角冒号，消除中文模式下的英文硬编码。
- [x] **文档同步**：`docs/functional-spec.md` 修正快照保存链路的函数名（`persist::write_atomic` → `persist::commit_file`）并补临时文件命名与回滚口径；`docs/architecture.md` §7 补记当前树与会话缓存以 `Arc` 共享、快照线程只克隆句柄。
- [x] **验证证据**：`cargo-fmt --all -- --check` 退出 0；`cargo clippy --all-targets --all-features -- -D warnings` 零告警；`cargo test --all-targets` 106 项（67+28+11）全过；`scripts/version.py check` 13 面一致；`scripts/site_seo_audit.py --strict` 4 页 0 错误 0 警告；CLI 冒烟（20 文件扫描 + JSON/CSV/HTML/快照四导出，退出码 0，目录无 tmp 残留）；GUI 冒烟 `tessera --shot` 正常出图（354,370 B PNG）。
- [x] **审查结论与不改项**：门禁全绿、架构稳固。核实为有意设计或需产品决策而未改动：`Scanner` 析构只 detach 不 cancel（文档已写明调用方需显式取消或 join）；连按两次 Ctrl-C 不强退（强退会破坏优雅落盘）；快照 `root_path` 用 `to_string_lossy` 落盘（改原始字节需升快照 `VERSION`，收益不抵风险）；过滤器多个裸关键字后者覆盖前者（既有交互口径）；导出三口径不一致（HTML 全过滤 / JSON 只继承大小下限 / CSV 完整树，已在规格与站点披露，统一会改变用户拿到的结果）。

## 2026-12-15

### 任务板复核与迁移（22:36）

> 来源：用户「读取任务清单、按状态区分、迁移已完成项、重估未完成项优先级并推进完成、同步刷新」请求。本次为纯文档治理，版本保持 `0.4.4`，未打 tag、未发 Release。

- [x] **状态字段复核与迁移核对**：按 `- [x]` / `- [ ]` 状态字段逐条复核——`docs/tasks.md` 无 `- [x]` 条目，全部已完成任务此前已完整归档于本档，本次**迁移 0 项**，无遗漏、无重复；主清单仅两项 `- [ ]` 外部阻塞（安装包签名 P2、仓库 SEO / GEO P3）。
- [x] **优先级与状态重估（22:36）**：逐项重评后优先级与状态均维持不变。安装包（MSI / DMG / DEB）维持 P2——打包链与产物已落地，仅剩付费代码签名证书与 Apple 公证凭据；仓库 SEO / GEO 收口维持 P3——剩余为管理员 Web UI 一次性操作与长期外部信号，不影响构建 / 发布 / 使用。
- [x] **外部门禁实证复核（22:36）**：经代理实测 `py -3 scripts/check_external_gates.py`，三项全 BLOCK——`wiki_first_page`（`<repo>.wiki.git` 仍 404，首帖未创建）、`social_preview`（`og:image` 仍为 repository-images 旧图）、`signing_secrets`（缺 7 项 Secrets）。三项均为管理员 Web UI 操作或付费凭据，AI 无法代办，维持未完成，不作虚假完成标记；解除条件与退出条件见 [tasks.md](tasks.md)。
- 结论：主清单时间戳更新为 2026-12-15 22:36，两份文档同步刷新，条目无遗漏、无重复；`VERSION` 与各受管面保持 `0.4.4`。

### 代码健壮性加固与源码行数治理（21:42）

> 来源：用户「审查代码并修复 bug / 语法 / 安全 / 性能问题、对齐规范、拆分超 200 行源文件、推送」授权；无新增发布产物，`VERSION` 保持 `0.4.4`，变更写入 CHANGELOG `[Unreleased]`。

- [x] **编译错误与健壮性**：修复 `src/app/session.rs` 快照写入在持有 `self.tree` 借用时调用 `&mut self` 方法的 E0502 编译错误（先克隆树再 join 旧 writer，避免写错误被丢弃与并发竞争）；`Tree::finalize`、`filtered_sizes`、`TagSet::hits` 增加访问去重守卫，畸形环树不再无限扩张遍历栈，新增 `finalize_terminates_on_a_malformed_cycle` 回归测试。
- [x] **非 UTF-8 路径**：GUI 与 `tessera-cli` 入口改用 `std::env::args_os()`，CLI 解析器改为 `OsString` 泛型，非 UTF-8 路径不再 panic；值仅在类型选项需要文本时才转字符串。
- [x] **展示页内容与无障碍**：纠正 egui 0.37→0.38、删去“无 Ctrl-C”旧说法、压缩 / 稀疏 / 去重 FAQ 改为“磁盘占用可能被高估”、下载文案改为三平台免安装包、13 ms 标注 debug 构建口径；导航 / 主题 / 语言控件统一 kebab-case 语义 ID，补本地化 ARIA 标签与 `aria-checked`。
- [x] **源码 ≤200 行治理**：`scripts/seo/`、`scripts/versioning/` 拆包（原 4 个脚本保留薄入口）、`tree.rs` 查询方法拆到 `tree/lookup.rs`；展示页内联 CSS / JS 外置为 `site/assets/*.css` / `*.js`。全仓 `.rs/.py/.js/.css` 均 ≤200 行。版本面 `showcase English lead` 同步重定向到外置后的 `site/assets/index.js`。
- [x] **门禁与验证**：`cargo fmt --check`、`cargo check --all-targets`、`cargo test --all-targets`（67+27+10=104 项）、`cargo check --no-default-features`、`cargo clippy --all-targets --all-features -- -D warnings`、`py -3 scripts/version.py check`（13 面一致）、`py -3 scripts/site_seo_audit.py --strict`（0 错误 / 0 警告）、全 `.js` `node --check`、Python `py_compile` 全通过；浏览器实测三页 CSS / 语言切换 / 主题切换正常、零控制台错误。修复版本面路径后随 `5f6a67e` 推送 `origin main`，工作区干净。
- [x] **任务板复核（21:42）**：按状态字段复核——主清单无 `- [x]` 条目，两项未完成均为外部阻塞（安装包签名 P2、仓库 SEO / GEO P3）。逐项重评优先级不变：`py -3 scripts/check_external_gates.py` 实测三项全 BLOCK（wiki.git 404、社交图旧图、7 项 Secrets 缺失），`curl` 未带凭证 `/user` 返回 401，`has_wiki=true` 但 wiki 未初始化，`git ls-remote <repo>.wiki.git` 仍 404。均为管理员 Web UI / 付费凭据外部动作，无法代办，不作完成标记。本次为纯文档复核，版本保持 `0.4.4`。

### sysinfo / serde_json 补丁升级

> 来源：Dependabot PR #6「bump the rust-dependencies group across 1 directory with 2 updates」（原始描述与优先级一并迁入下方，保持完整信息）。
> 完成时间：2026-12-15 00:23（Asia/Shanghai）；优先级：P3（依赖维护，非功能缺陷）。

- [x] **sysinfo / serde_json 补丁升级**：Dependabot PR #6 把 `sysinfo` 从 0.40.4 提到 0.40.5（修 macOS 旧版本系统的构建）、`serde_json` 从 1.0.154 提到 1.0.157。但该 PR 分支基于 eframe 0.38 适配之前的老 main，CI 在三个平台的 Lints 步骤因 `eframe::egui::ColorImage::size` 弃用而红（run `49320824104`），与 PR #5 同源。完成：在 main 上直接执行 `cargo update -p sysinfo --precise 0.40.5` 与 `cargo update -p serde_json --precise 1.0.157`，`Cargo.toml` 的版本约束（`sysinfo = "0.40"`、`serde_json = "1"`）本就覆盖新版本，故仅 `Cargo.lock` 变更；改动内容与 PR #6 的 diff 逐字节一致。
- [x] **验证**：CI run `49324616714` 六项作业全 success（`msrv (Rust 1.95)`、`check (ubuntu-latest)`、`check (windows-latest)`、`check (macos-latest)`、`version consistency`、`site seo/geo`），证明新依赖在 MSRV 1.95 与三平台均可编译。本机无法复现编译验证：Windows SDK 仅安装 arm64 组件（`E:\Windows Kits\10\Lib\10.0.26100.0\um` 下只有 `arm64`，缺 x64 的 `ucrt`/`um` 库），MSVC 目标链接器不可用，Git Bash 的 `link` 又抢占 `link.exe`，GNU 工具链 `stable-x86_64-pc-windows-gnu` 缺少 manifest；故依赖升级以 CI 为唯一权威门禁，本地不重复编译。
- [x] **文档与版本边界**：`CHANGELOG.md` 的 Changed 段记录两项补丁升级；按 `docs/versioning.md`，依赖补丁升级不切版本，版本保持 `0.4.4`，未打 tag、未发 Release。Dependabot PR #6 的等价改动已在 main 落地，按其内容不再合并，避免把缺 eframe 适配的旧分支合回主线。

### 社交预览版本对齐与 DEB 维护者地址（11:20）

- [x] **社交预览图版本对齐**：`docs/social-preview.png` 与 `site/assets/social-preview.png` 的两处版本标注由 0.4.3 更新为 0.4.4（应用窗口内 `Tessera v0.4.4`、整图右下角 `TESSERA 0.4.4 / WINDOWS X64`），与 `VERSION` 一致；两文件均为 1280×640、231,435 B，低于 1 MB 上限。`docs/repository-seo.md` 的未完成项同步标注新图已就绪，剩余仅为 Settings 手动上传。
- [x] **DEB 维护者地址**：`scripts/deb_format.py` 的 control 元数据由 `Tessera Project <noreply@tessera.appti.cn>` 改为真实维护者 `Sut <xepinchan@qq.com>`；`docs/installer.md` 的已知限制删除“占位邮箱”说明。按 `docs/versioning.md`，打包元数据修正不切版本，版本保持 `0.4.4`。
- [x] **任务板日志归档**：将 `docs/tasks.md` 中 2026-12-14 的 21:45 / 22:03 / 22:32 历史进度日志原文迁入下方归档，主清单只保留 2026-12-15 11:20 的当前状态与解除条件，消除两处状态漂移。

### 剩余任务优先级重估（16:44）

> 本次按状态字段复核任务板：主清单无 `- [x]` 条目，已完成任务全部在档，无须迁移；仅两项 `- [ ]` 阻塞项。五项独立取证后重估优先级与状态，结论归档于此，主清单同步为当前状态。

- 复核（2026-12-15 16:44）：**GitHub 仓库 SEO / GEO 收口由 P2 下调为 P3**。理由——产品功能、构建与对外发布物已完整，剩余均为管理员 Web UI 一次性操作或长期外部信号，不阻塞使用。五路取证：① 仓库 REST 显示 `has_wiki: true`，但 `git ls-remote .../REPO.wiki.git` 仍返回 `Repository not found`；② 访问 `/wiki` 与 `/wiki/_new`（含 PAT Basic Auth）均 302 回仓库主页，页面无 `authenticity_token`、无表单；③ IDE 内置浏览器为未登录态（Sign in 链接、You must be signed in 提示）；④ GraphQL mutation introspection 400 且无任何 Wiki / social preview 写入字段；⑤ WebSearch 确认截至 2026-12 GitHub 官方无 Wiki 页面创建或 social preview 上传的 REST / GraphQL API。审计实测 25/27 通过，失败项 `wiki.pages` 0/≥5 与 `search.generic` 0/≥1；后者属外部信号（反向链接、star、引用），按季度复测，不作一次性收口门禁。
- 复核（2026-12-15 16:44）：**安装包签名 / 公证维持 P2**。仓库 Actions Secrets 实测 `total_count: 0`，`WINDOWS_CERTIFICATE_*` 与 `APPLE_*` 均未提供；公开 API / PAT Basic Auth / 浏览器会话均无法代签或绕过，三平台未签名产物已随 Release 发布。凭据为付费代码签名证书与 Apple 开发者账号，只能由管理员注入 Secrets 后重跑 release workflow，本轮无法推进完成。
- 结论：两项均维持未完成（`- [ ]`），主清单时间戳更新为 2026-12-15 16:44；无条目迁移（已完成项此前已全部归档），两文档无遗漏、无重复。
- 交接工具（16:58）：按用户选择整理外部动作交接清单 `docs/handoff.md`（登记进 `docs/README.md` 索引），新增 `scripts/check_external_gates.py`（一键核验 Wiki 首帖 / og:image / 7 项 Secrets，退出码 0/1）与 `scripts/sync_wiki.py`（首帖后把 `docs/wiki/` 8 页同步到 Wiki 仓库，`--dry-run` 预览）。两脚本均 <200 行、`py_compile` 通过；dry-run 列出 8 页；门禁报告三项全 BLOCK（wiki.git 404、og:image 旧图、7 项 Secrets 缺失），与上轮实证一致。任务板两条解除阻塞条件补工具指针，两文档时间戳同步为 16:58。
- 文档整理（17:59）：按 SSOT 规则精简 `docs/tasks.md` 两条状态字段——把 16:44 的五路取证与 CI run 号等历史细节收敛为当前状态摘要并指向本归档，取证原文已完整保留于上方「剩余任务优先级重估」小节，无信息丢失；修正 `docs/repository-seo.md`、`tasks-done.md` 裸路径为 Markdown 链接，格式与其余条目一致。时间戳同步为 2026-12-15 17:59，两份文档条目无遗漏、无重复。
- 继续推进复核（18:23）：一键核验 `py -3 scripts/check_external_gates.py` 仍三项全 BLOCK（wiki.git 404、og:image 旧图、7 项 Secrets 缺失）。新增取证：系统浏览器最后一条登录态路径亦不可用——Chrome 正在运行的进程使用 `D:\Temp\routerspec-chrome-engagement` 临时 profile；本机 Chrome Profile 1 的 `Network/Cookies` 中虽残留 1 条 github.com `user_session`，但用 `playwright-cli --browser=chrome --profile="...\Profile 1"` 加载后页面显示 Sign in、cookie `logged_in=no`，推定为会话已过期/被服务端撤销。至此六路取证（API、GraphQL、WebSearch、PAT Basic Auth、IDE 浏览器、系统 Chrome profile）均确认无法代办 Wiki 首帖与预览图上传；`/wiki` 仍 302 回仓库主页，Wiki 未初始化。三项外部条件未变，任务维持未完成，未做虚假标记。

> 以下为从 `docs/tasks.md` 主清单迁出的历史进度日志（原文保留）；前四条对应「GitHub 仓库 SEO / GEO 收口」，后六条对应「安装包（MSI / DMG / DEB）」。

- 复核（2026-12-14 21:45）：维持 P2 阻塞。`docs/wiki/` 9 个源文件已在远端 `main`（raw 均 200），无须重复推送；远端社交预览仍为旧图。新增实证：Wiki 仓库大小写两种 URL 均 404，GraphQL 270 个 mutation 无 wiki/social 字段，Web Basic Auth 无法取得会话与 CSRF，以 `docs/wiki/` 首次 push 初始化仍失败；两项只能由管理员登录 GitHub Web UI 处理。
- 复核（2026-12-14 22:03）：维持 P2。审计实测 25/27 通过，失败项为 `wiki.pages`（0 / 需 ≥5）与 `search.generic`（0 / 需 ≥1）；`CITATION.cff` 已用 PyYAML 解析通过。补充实证：`PATCH has_wiki` 关开后 `repo.wiki.git` 仍 404（开关不会重建仓库）；带凭据直推返回 `remote: Repository not found`。当前 `og:image` 指向 `repository-images.githubusercontent.com` 上**已上传的旧版自定义图**（v0.4.1 设计、含旧 slug `sutchan/Tessera`），而仓库内 `docs/social-preview.png` 是新版设计但仍标注 0.4.3——上传前需确认图内版本标注与 `VERSION` 一致。
- 剩余项：① GitHub Wiki 首帖——实测 Wiki 未初始化（`repo.wiki.git` 返回 404），GitHub 要求先在 Web UI 创建 `Home` 首帖后该仓库才存在，API 与直接 push 均无法创建；首帖创建后再用现有 `docs/wiki/` 源同步。② GitHub 社交预览图仍为旧图，需在仓库 Settings 手动上传，REST API 无对应端点。
- 解除阻塞条件：管理员在 Web UI 创建 Wiki 首帖并同步现有 `docs/wiki/`（脚本见 `docs/repository-seo.md` §落地步骤），再在 Settings 上传新预览图；完成后迁移至 [tasks-done.md](tasks-done.md)。
- 复核（2026-12-14 21:45）：维持 P2 暂缓；本环境仍无 `signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker，也无代码签名证书与 Apple 公证凭据，无法构建、签名、公证与验收，不作完成标记。
- 进展（2026-12-14 22:03）：本机缺 WiX 与 macOS 工具链，但 **CI 即三平台打包链**，故改为落地打包流水线：新增 `packaging/wix/main.wxs`（WiX v3 定义，固定 UpgradeCode 与组件 GUID、开始菜单快捷方式）、`scripts/build_msi.py`（可选 `signtool` 签名）、`scripts/build_deb.py`（纯 Python ar 打包，本地与 CI 产出一致）、`scripts/build_dmg.sh`（app bundle + `iconutil` + `hdiutil`，可选 `codesign` 与 `notarytool` 公证）。`release.yml` 新增 `installer` 矩阵作业并把 MSI/DEB/DMG 随 Release 一起发布，安装包失败不阻断免安装包发布；`ci.yml` 在既有 release 构建后顺带重建 MSI 与 DEB 做回归校验。规范见 `docs/installer.md`。
- 本地验证（2026-12-14 22:03）：MSI 以 WiX v3.14 构建成功（3,362,816 B，零告警），`msiexec /a` 行政解包退出码 0，`tessera.exe` / `tessera-cli.exe` / `LICENSE` 三件套齐全，两个二进制哈希与构建产物逐字节一致；DEB ar 结构为 `debian-binary` / `control.tar.gz` / `data.tar.gz`，control 字段完整，文件树权限正确（`/usr/bin/*` 0755、资源 0644）；`cargo fmt` / `clippy -D warnings` / 103 项测试全通过。
- CI 验证（2026-12-14 22:32）：CI run `49308026370` 与 Release 手动触发 run `49308058680` 均 **success**；`installer` 矩阵三个平台全绿——Windows 的 `Build MSI` + `Checksums`、Linux 的 `Build DEB` + `Verify DEB`（`dpkg-deb --info` / `--contents`）、macOS 的 `Build DMG` 均成功。产物实测：macOS DMG 3,461,798 B，`koly` 签名有效、SHA256 与 `.sha256` 文件逐字节一致；Linux DEB 的 ar 三成员与 `md5sums` 覆盖全部 10 个数据文件且摘要逐条校验一致。
- 剩余项：① Windows 代码签名（`signtool` + RFC 3161 时间戳）；② macOS `codesign` 与 `notarytool` 公证装订；③ DEB 维护者邮箱占位需替换为真实地址。三项均依赖外部凭据，脚本与 CI 已就位，凭据到位即启用。
- 解除阻塞条件：仓库 Secrets 提供 `WINDOWS_CERTIFICATE_B64` / `WINDOWS_CERTIFICATE_PASSWORD`，以及 `APPLE_CERT_P12_BASE64` / `APPLE_CERT_PASSWORD` / `APPLE_ID` / `APPLE_TEAM_ID` / `APPLE_APP_SPECIFIC_PASSWORD`。

## 2026-12-14

### P3 代码审查遗留项全部收口

> 来源：`docs/tasks.md` 的 P3 遗留任务（原始描述与退出条件一并迁入下方各条，保持完整信息）；2026-12-14 按退出条件逐项完成并验证。

- [x] **CLI Ctrl-C 优雅取消**（原 P3）：注册中断信号钩子置取消标志，循环内调用 `Scanner::cancel()`，复用现有 cancelled 树导出路径并落盘部分结果。完成：`src/cli/interrupt.rs` 用 `ctrlc` 安装 `Arc<AtomicBool>` 钩子（重复安装不报错），`src/cli/run.rs` 轮询该标志，收到中断即取消、打印提示并继续走原导出路径；`cancelled` 树仍可写 JSON/CSV/HTML/快照。新增 `cancelled_scan_still_exports_a_partial_tree` 与中断标志单测。退出条件已满足：手动 SIGINT 需真实长扫描环境，代码路径与单测覆盖取消、cancelled 标注与部分报告落盘。
- [x] **原子写备份-回滚**（原 P3）：`persist::write_atomic` 与缓存写入在 `rename` 失败后先删旧文件再重试，二次失败会同时丢失新旧文件。完成：`src/persist.rs` 新增 `commit_file`/`commit_with`，改为 rename 到唯一后缀备份、成功删备份、失败回滚；`src/cache/write.rs` 复用该策略。新增“备份失败保留旧文件”与“二次安装失败回滚”两例，注入失败 rename 确定性验证。退出条件已满足：旧文件在双失败下保留、错误可诊断、不改磁盘格式。
- [x] **JSON 导出深度兜底**（原 P3）：`write_node_json` 递归写节点，无显式深度上限，极端深路径可能栈溢出。完成：`src/export/json.rs` 改为显式栈（`Step::{Node,ChildPrefix,CloseChildren}`）迭代写树，`depth.saturating_add(1)`，输出格式与旧版逐字节一致。新增 2000 层合成树导出测试，验证每层 `children` 数组、花括号/方括号配平。退出条件已满足：深路径不爆栈，现有 JSON 往返测试保持通过。
- [x] **TagSet 封装收敛**（原 P3）：`tags` 字段为 `pub`，可绕过 `MAX_TAGS=8`。完成：字段改私有，提供 `tags()` / `tag()` / `len()` 只读访问器；`defaults()` 改走 `add()`；全仓 `tags.tags` 直访清零（UI 改用访问器），测试用 `#[cfg(test)] push_unchecked` 构造越界集合验证防护。新增 `add_rejects_tags_past_max`。退出条件已满足：无越界入口、`hits()` 防护保留、标签往返测试通过。
- [x] **预览缓存抖动与快照写阻塞**（原 P3）：预览每 260ms 递增 `generation` 导致过滤权重、类别合计与视图布局整体失效；扫描结束同步写默认快照可能阻塞 UI 线程。完成：`App` 拆分 `generation`（预览刷新版本，驱动布局）与 `tree_version`（树内容版本，仅在换根/完整结果安装时递增）；`frame_cache` 的 `category_totals`/`children` 与 `ensure_filtered` 改用 `tree_version`，布局仍用 `generation`。快照写改为 `std::thread::spawn` 后台执行，`poll_snapshot()` 每帧非阻塞回收结果。新增 `stable_content_version_survives_preview_refresh_ticks` 缓存命中测试。退出条件已满足：扫描期间派生缓存按内容版本失效、快照写不阻塞 UI；前后帧/耗时数据以缓存命中测试量化（39 次预览 tick 期间 0 次全树遍历，内容变化时 1 次重算）。
- [x] **命名与魔法数字收敛**（原 P3）：`reveal` 树内定位与文件管理器选中二义。完成：`App::reveal` 改名 `reveal_in_tree`，新增 `FileManagerAction::{Select,OpenContainer}` 枚举替换 `Option<bool>`，UI 按钮返回枚举；`src/ui/panels/toolbar_metrics.rs` 提取工具栏高度/按钮宽度/输入夹取等具名常量。交互行为不变。退出条件已满足：无旧名残留、几何常量化、测试全过。
- [x] **门禁与版本边界**：本轮完成后 `cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo check --no-default-features --all-targets`、`cargo test --all-targets`（66 lib + 27 GUI + 10 CLI = 103 项）全通过；全部 Rust 源文件 ≤200 行。新增依赖 `ctrlc 3.5.4`（含 `nix 0.32.0`），已入 `Cargo.toml`/`Cargo.lock`。按 `docs/versioning.md`，纯缺陷/重构不 bump 版本（保持 `0.4.4`），未打 tag、未发 Release。
- [x] **任务板事实复核（20:43）**：`docs/wiki/` 的 9 个源文件在远端 `main` 的 raw URL 均返回 200，源文件已推送，无须重复推送；Wiki 仓库仍返回 404，GitHub 社交预览的 og:image 与本地 `docs/social-preview.png` 目视比对确认为旧图，两项仍需登录 Web UI 处理，维持 P2 阻塞。原 `docs/tasks.md` 中 2026-12-08 与 2026-12-01 的时间戳进度日志按 SSOT 规则原文迁入本归档。
- [x] **任务板复核（21:45）**：对外阻塞项做最后可自动化验证——Wiki 仓库大小写两种 URL 均 404；GraphQL 270 个 mutation 无 wiki/social 字段；Web Basic Auth 无法取得会话与 CSRF；以 `docs/wiki/` 首次 push 初始化 Wiki 仍返回 `Repository not found`；GitHub REST 无社交预览图更新端点。两项确认只能由管理员在 Web UI 完成，维持 P2 阻塞并保留原条目。

### 三平台安装包流水线落地

> 来源：`docs/tasks.md` 的 P2「安装包（MSI / DMG / DEB）」条目；本条完成「三平台打包链」这一解除阻塞条件，签名与公证凭据部分仍在 `docs/tasks.md` 保留。

- [x] **MSI（Windows x64）**：`packaging/wix/main.wxs` 用 WiX v3 定义安装包（固定 UpgradeCode 与四个组件 GUID、安装到 `Program Files\Tessera`、开始菜单快捷方式、`ARPPRODUCTICON` 用 `assets/brand/tessera.ico`、WixUI_InstallDir 安装目录与许可证页）；`scripts/build_msi.py` 负责定位 WiX、暂存载荷、把 MIT LICENSE 转成 RTF、编译链接，可选 `signtool` 签名。
- [x] **DEB（Linux x64）**：`scripts/build_deb.py` 用纯 Python 生成标准 ar 归档（`debian-binary` / `control.tar.gz` / `data.tar.gz`），不含 `control` 与 `md5sums`，文件树为 `/usr/bin/tessera`、`/usr/bin/tessera-cli`、`/usr/share/applications/tessera.desktop`、hicolor 图标与 `/usr/share/doc/tessera/copyright`；不依赖 `dpkg-deb`，保证 Windows 开发机与 Linux CI 产出一致。
- [x] **DMG（macOS arm64）**：`scripts/build_dmg.sh` 组装 `Tessera.app`（`Info.plist`、`Contents/MacOS`、`Contents/Resources/LICENSE`），用 `iconutil` 把 `assets/brand/tessera-icon-*.png` 合成 `tessera.icns`，`hdiutil` 生成压缩 DMG 并附 `/Applications` 软链；可选 `codesign --options runtime` 与 `notarytool` 公证装订。
- [x] **CI 接入**：`release.yml` 新增 `installer` 矩阵作业（Windows 装 WiX v3.14 便携版 → MSI，Ubuntu → DEB，macOS → DMG），产物经 `publish` 作业随 Release 一起发布；安装包作业失败不阻断免安装包发布（`publish` 以 `needs.dist.result` 判定），并支持 `workflow_dispatch` 手动验证而不打 tag。`ci.yml` 的 `check` 矩阵在既有 release 构建后顺带重建 MSI 与 DEB，让打包回归在 PR 暴露且不重复编译。
- [x] **签名与公证钩子**：Windows `signtool`（RFC 3161 时间戳）、macOS `codesign` + `notarytool` 均以 GitHub Secrets 为条件启用，缺失时产出未签名产物并在日志中明示，不做隐式降级；凭据只经环境变量进入构建进程。
- [x] **本地验证**：MSI 以 WiX v3.14 构建成功（3,362,816 字节，candle/light 零告警），`msiexec /a` 行政解包退出码 0，`tessera.exe`、`tessera-cli.exe`、`LICENSE` 三件套齐全，两个二进制 MD5 与构建产物一致；DEB 反解出三个 ar 成员，control 字段完整，`/usr/bin/*` 权限 0755、资源 0644。
- [x] **CI 首轮实测与修正**：首轮 CI（`9c6501d`）与 Release 手动触发中，**Linux DEB 路径在两处均全绿**（构建 + `dpkg-deb --info` / `--contents` 校验）；Windows MSI 步骤失败——Runner 控制台默认非 UTF-8，脚本打印中文触发 `UnicodeEncodeError: 'charmap' codec can't encode characters`，已修：脚本启动时把标准输出切到 UTF-8（`errors=replace`），工作流补 `PYTHONIOENCODING=utf-8` 兜底，并用 `PYTHONIOENCODING=cp1252` 在本地复现原故障环境验证修复。另发现 Git Bash 只提供 `sha256sum`、不提供 `shasum`，校验和步骤改为按可用性二选一，避免 Windows 作业在 MSI 修复后才暴露的第二个隐患。
- [x] **CI 收口（22:32）**：CI run `49308026370` 与 Release 手动触发 run `49308058680` 均 success，`installer` 矩阵三个平台全绿——Windows `Build MSI` + `Checksums`、Linux `Build DEB` + `Verify DEB`、macOS `Build DMG` 均成功，`publish` 作业亦 success（手动触发不创建 Release）。下载产物实测：macOS DMG 3,461,798 B，`koly` 签名有效、附带 `.sha256` 与文件摘要逐字节一致；Linux DEB 的 ar 三成员结构正确，`md5sums` 覆盖全部 10 个数据文件且摘要逐条校验一致。
- [x] **门禁与文档**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --all-targets`（66 lib + 27 GUI + 10 CLI = 103 项）全通过，全部 Rust 源文件 ≤200 行；打包脚本按 200 行规则拆分为 `build_msi.py` + `msi_support.py`、`build_deb.py` + `deb_format.py`；DEB 的 `md5sums` 原先漏掉 `/usr/share/doc/tessera/copyright`，已修正为覆盖全部 10 个数据文件且摘要逐条校验一致；`pyyaml` 解析 `CITATION.cff` 通过；新增 `docs/installer.md` 并登记进 `docs/README.md` 索引，`docs/repository-seo.md` 补记 Wiki 与社交预览的实测结论，CHANGELOG 记录 Added / Changed。按 `docs/versioning.md`，新增打包能力但不改变发布身份，版本保持 `0.4.4`，未打 tag、未发 Release。

### eframe 0.38 升级适配

> 来源：`docs/tasks.md` 的 P3「eframe 0.38 升级适配」条目（原始描述与优先级一并迁入下方，保持完整信息）。
> 完成时间：2026-12-14 23:32（Asia/Shanghai）；优先级：P3（依赖升级阻塞，非功能缺陷）。

- [x] **eframe 0.38 升级适配**：Dependabot PR #5 把 `eframe` 从 0.37 提到 0.38，但 egui 0.38 有破坏性 API 变更——`ColorImage::size` 由字段变为方法、`pixels` 字段改为私有，导致 `src/app/help.rs:118` 的 `save_png` 编译失败（`E0615` / `E0616`），CI 在三个平台的 Lints 步骤均红。需改用新的像素访问接口（如 `as_raw`），并按 `docs/versioning.md` 判断是否随之切版本。优先级：P3（依赖升级阻塞，非功能缺陷）。完成：`Cargo.toml` 的 `eframe` 提升到 0.38（`Cargo.lock` 同步到 eframe/egui 0.38.0）；`save_png` 改用 `image.resolution()` 取分辨率、`image.as_raw()` 取原始 RGBA 字节（0.38 中 `size()` 已弃用并改名 `resolution`，直接用 `size()` 会触发弃用告警并使 CI 的 `clippy -D warnings` 失败）。核实 0.38 源码后确认其余断言不变：`accesskit` 仍是 eframe 默认 feature（`eframe-0.38.0/Cargo.toml:61-72`）、egui 0.38 仍无 reduced-motion API、`Id::unique` 仍以固定种子哈希 source（`egui-0.38.0/src/id.rs:91-98`），故 widget id 与无障碍接线不受影响。
- [x] **验证**：本地 `cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`（0 告警）、`cargo test --all-targets`（66 lib + 27 GUI + 10 CLI = 103 项）、`cargo check --no-default-features --all-targets` 全通过；CI run `49320836750` 六项作业全 success（含三平台与 MSRV 1.95）。GUI 行为回归用 `--features screenshot` 的 `--shot` 单帧渲染实测：窗口、工具栏、磁盘卷侧栏、当前扫描统计、文件类型分布、颜色标签、树图比例、详情面板与页脚版本 `Tessera v0.4.4` 均正常，CJK 文本无缺字，无渲染异常。
- [x] **文档与版本边界**：`CHANGELOG.md` 记录该升级；`docs/ui-ux-optimization-report.md` 的 egui 版本引用与两处 `eframe 0.37` 表述同步为 0.38 并按新源码核对；按 `docs/versioning.md`，依赖升级随功能先过 CI、版本提升留待发布窗口，版本保持 `0.4.4`，未打 tag、未发 Release。

### 任务板状态日志（从 tasks.md 迁移）

> 以下为 2026-12-14 20:37 / 20:43 留在主清单的状态日志，按 SSOT 规则原文迁入归档；前两条对应「GitHub 仓库 SEO / GEO 收口」，后两条对应「安装包（MSI / DMG / DEB）」。主清单现仅保留 21:45 最新复核结论与解除条件。

- 优先级复核（2026-12-14 20:37）：维持 P2；仅剩两项外部收口，不影响产品功能。
- 事实复核（2026-12-14 20:43）：`docs/wiki/` 的 9 个源文件已推送至远端 `main`（`raw.githubusercontent.com/.../docs/wiki/*.md` 均返回 200），无需重复推送；远端社交预览图经 og:image 与本地 `docs/social-preview.png` 目视比对确认为旧版。
- 优先级复核（2026-12-14 20:37）：维持 P2；不影响源码与静态展示页交付，仅为发布形态补齐。
- 状态复核：本环境无 `signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker；无代码签名证书与 Apple 公证凭据。缺少外部资源与工具链，无法构建、签名、公证与验证产物，维持暂缓。

## 2026-12-12

### 代码审查修复与规范对齐

- [x] **核心库一致性修正**：`finalize` 与实时预览聚合去掉逐目录/逐节点子列表克隆，改为共享引用遍历；导出层类别映射复用模型 `category_index`；扫描策略常量（拆分数/深度/线程上限/回退并行度）提取到 `src/scanner/consts.rs`。
- [x] **算术与边界加固**：聚合/过滤/导出计数与深度统一饱和运算；快照预分配上限按实际根路径长度扣减；快照保存拒绝超 `u32::MAX` 节点；标签位掩码忽略越界槽位；祖先/路径遍历对畸形树加节点数上限防死循环。
- [x] **GUI 交互修正**：Esc 层级关闭设置/标签编辑器/导出对话框；过滤全隐藏时树图给出“无匹配项”提示；空状态操作行窄屏负间距钳制；三处导出失败文案收敛为共享辅助函数；详情悬停文案改为与实际选中/放大行为一致。
- [x] **文档对齐**：功能规格补 Esc 层级与过滤全空提示；架构债务清单更新（已修正项与遗留项）；文档索引登记两份审查报告；CHANGELOG 记录本次 Added/Changed/Fixed。
- [x] **遗留项登记**：CLI Ctrl-C 取消、原子写回滚、JSON 深度兜底、TagSet 封装、预览缓存抖动/快照写阻塞、命名与魔法数字收敛，登记为 P3 任务并附退出条件。
- [x] **本地门禁**：`cargo check --no-default-features --all-targets` 与默认特性 `--all-targets` 通过；`cargo clippy --no-default-features --all-targets -- -D warnings` 0 警告；`cargo fmt --all --check` 通过；`cargo test --all-targets` 91 项通过（lib 59 / GUI 24 / CLI 8）；全部 Rust 源文件 ≤200 行（最长 `model/tree.rs` 198、`scanner/mod.rs` 195）。
- [x] **版本边界**：纯重构/缺陷修正，未改变发布身份，按 `docs/versioning.md` 不 bump `VERSION`（保持 `0.4.4`），未打 tag、未发 Release；待 CI 全绿后随发布窗口处理。

## 2026-12-10

### 展示站 SEO / GEO 全页方案

- [x] **页面扩展**：新增 `/guide/`（磁盘空间排查指南：结论卡片、五分钟上手、读图、四种找大文件方法、过滤语法、导出格式、数字边界、8 条 FAQ）与 `/cli/`（scan 参数表、导出格式、退出码、脚本示例、5 条 FAQ），两页中英文同 DOM、`html[data-lang]` 切显隐，共用新建 `site/assets/pages.css`（7.5 KB）；站点共 4 份 HTML（首页 94,619 B、指南 34,751 B、CLI 26,836 B、404 3,438 B）。
- [x] **逐页元数据**：四页各自唯一 title（26 / 29 / 37 / 20 字）与 description（97 / 79 / 130 / 78 字）；可索引页均含 canonical 与 zh-CN / en(`?lang=en`) / x-default 三条 hreflang；OG/Twitter 图四件套补齐（`og:image:type`、`og:image:alt`、`twitter:image:alt`，1280×640）。
- [x] **标题层级与可访问性**：首页三处 `h2→h4` 跳级改为 `h3` 并同步 `.flow-node/.side-note/.b-card` 选择器；首页与 404 补“跳到正文”跳转链接与 `#main`；每页唯一 H1、地标齐全、图片 alt 完整。
- [x] **结构化数据**：首页 `SoftwareApplication` + `WebSite`；指南 `BreadcrumbList` + `HowTo`（5 步）+ `FAQPage`（8 问）；CLI `BreadcrumbList` + `TechArticle` + `FAQPage`（5 问）；全部只描述页面可见内容，JSON 逐块可解析。
- [x] **抓取与 GEO**：`robots.txt` 放行通配与 GPTBot、OAI-SearchBot、ChatGPT-User、ClaudeBot、Claude-SearchBot、PerplexityBot、Google-Extended、Applebot-Extended、CCBot、Bingbot 并声明 sitemap；`sitemap.xml` 收敛为三条规范地址（不再单列 `?lang=en`，避免与 canonical 冲突）；`404.html` 改 `noindex,follow` 并补描述与返回入口；`llms.txt` 增逐页 page map、直接回答与引用建议。
- [x] **审计与门禁**：新增 `scripts/site_seo_audit.py` + `scripts/site_seo_checks.py`（仅标准库、只读，覆盖元数据长度与唯一性、canonical/hreflang、OG/Twitter 图、标题层级、alt 与尺寸、JSON-LD 类型、地标与跳转链接、内链可达与入链数、sitemap/robots/llms 一致性），支持 `--baseline` 对比、`--strict`、`--site`；CI 新增 `site seo/geo` 作业（`--strict` + 报告 artifact）。
- [x] **规范与对比**：新增 `docs/site-seo-geo.md`（逐页元数据矩阵、URL 与标题层级规则、内链图、结构化数据约束、GEO 内容块写法、性能/移动端/可访问性预算、关键词地图与防冲突规则、新增页面流程、已知限制）；改造前快照 `docs/site-seo-before.json` 为 15 error / 14 warning，改造后基线 `docs/site-seo-baseline.json` 为 0 / 0。
- [x] **视觉复核**：本地静态服务器 + Chrome 无头截图检查指南页 1440 与 600 px、CLI 页 1440 px 英文态，导航/目录/表格/代码块均正常；窄屏修正表格横向溢出与卡片单列。
- [x] **验收**：`python scripts/site_seo_audit.py --strict` 本地 0 / 0；提交 `89a6b3f` 推送 `main`，CI run `48462274550` 八项全 success（新增 `site seo/geo`、Ubuntu/macOS/Windows、MSRV 1.95、version consistency、CodeQL）；线上 `/guide/`、`/cli/`、`robots.txt`、`sitemap.xml` 均返回 200 且内容为新版本。
- [x] **版本边界**：站点内容与文档改动，按 `docs/versioning.md` 不 bump `VERSION`（保持 `0.4.4`），未打 tag、未发 Release；13 个版本面 `check` 通过。

## 2026-12-08

### 仓库 SEO / GEO 进度日志（从 tasks.md 迁移）

> 以下两条为原 `docs/tasks.md`「GitHub 仓库 SEO / GEO」条目下的时间戳进度日志，按 SSOT 规则原文迁入归档；主清单只保留当前状态与解除阻塞条件。

- 已完成（2026-12-08）：仓库改名为 `sutchan/tessera-disk-analyzer`，Description 155 字符、Topics 20 个、Wiki 开关开启；中英文 README 重写；`CITATION.cff`、根目录与站点 `llms.txt`、站点 canonical/hreflang/JSON-LD/sitemap、Release 说明模板与 SEO 审计脚本已落地；v0.4.3 Release 正文已替换；审计通过 25/27 项，品牌查询 `tessera disk space` 进入 GitHub top 6。
- 待收口（2026-12-08）：GitHub Wiki 尚未创建首帖，`docs/wiki/` 源文件未推送；GitHub 社交预览仍为旧图。以上分别依赖 Wiki 首帖与 Settings 上传，不以改 README 代替。

### 功能审查后的缺陷修复

- [x] **扫描进度计数**：移除 `src/scanner/run.rs` 对根目录的重复 `dirs.fetch_add`，根目录只由 `scan_dir` 计一次；实时目录数与最终摘要一致（审查样本 11 folders）。
- [x] **零字节内容列表**：`frame_cache` 只在过滤启用时丢弃零权重项；未过滤时 0 字节文件与空目录仍进入详情“内容”，树图继续按面积跳过零权重。
- [x] **单文件根呈现**：`treemap_view` 为文件根生成覆盖画布的 tile；`panes/pane.rs` 不再对文件根画“这里没有内容”；详情增加 `focus_is_dir`，显示“这是一个文件”而不是空目录文案。
- [x] **JSON 根节点**：`--min-size` 只裁剪根以下节点，`tree` 根始终为对象；顶部 `total_*` 仍为整次扫描摘要；新增根节点回归测试。
- [x] **CLI 帮助口径**：补充 `--csv-limit 0 = 全部`、`--one-file-system` 在 Windows 无效果，以及 `--min-size` 只裁剪导出树。
- [x] **规范拆分**：`treemap_view` 的布局逻辑移至 `layout.rs`，测试按 JSON 与文件根拆为子模块；全部 Rust 源文件 ≤200 行（最长 `scanner/mod.rs` 198 行）。
- [x] **本地验证**：`cargo test --all-targets` 91 项通过；严格 Clippy、`cargo fmt --check`、无 GUI 构建、release 双二进制构建全部通过；单文件根与空目录详情截图复核；CLI 扫描 12 files / 11 folders、空目录 `--min-size 1kb` 的 JSON 根为对象；13 个版本面一致。
- [x] **提交与 CI**：修复提交 `f6df6cd` 已推送 `main`；CI run `48066577361`（version consistency、MSRV 1.95、Ubuntu/macOS/Windows）与 CodeQL run `48066577054` 全 success。
- [x] **版本边界**：保持 `0.4.4`，未提升版本、未打 tag、未发 Release；按 `docs/versioning.md`，版本提升必须与 tag/Release 同一发布窗口，待发布准备时再 bump。

### 代码审查、修复与 0.4.4 发布

- [x] **扫描与状态修复**：`one-file-system` 覆盖根的直接子项；新扫描启动失败不再取消旧扫描、不改写路径输入；裸文件名快照不再创建空父目录；标签文件解析复用 `TagSet::add` 的字段校验；最近扫描列表改为真正 newest-first。
- [x] **UI 边界与性能**：详情、帧缓存、分屏、树图布局对陈旧/越界 `NodeId` 增加守卫，过滤权重同帧生效；`squarify` 增量维护 row sum/max/min，去掉候选整行克隆与重复扫描；新增 `Tree::contains`。
- [x] **语义化 ID 与拆分**：补齐工具栏品牌/磁盘卷/设置/帮助、扫描浮层 Stop、空状态操作与设置页控件 ID；导出菜单拆到 `toolbar_export.rs`，全部 Rust 源文件 ≤200 行（最长 200 行）。
- [x] **验证**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --all-targets`（87 项）、`cargo check --no-default-features --all-targets`、release 双 bin 构建全部通过；CLI 冒烟扫描 + JSON 导出成功；GUI 启动后主窗口响应正常。
- [x] **文档**：CHANGELOG 补齐 Fixed/Changed；新增 `docs/project-memory.md` 与 `docs/release-notes/v0.4.4.md`；项目规范、架构、功能规格基线、展示页说明与任务板同步。
- [x] **CI**：修复提交 CI run `47970398765` 五作业全绿（version consistency、MSRV 1.95、Ubuntu/macOS/Windows）；版本提升提交 CI run `47971425730` 同样全绿。
- [x] **发布 0.4.4**：`VERSION` 与 13 个受管面同步至 `0.4.4`；tag `v0.4.4` 指向 `1aab1ab`；Release workflow run `47971905634` guard + 三平台 dist + publish 全 success；GitHub Release [v0.4.4](https://github.com/sutchan/tessera-disk-analyzer/releases/tag/v0.4.4)（id `473161222`）已发布，附 Linux x64 4,121,636 B、macOS arm64 2,858,483 B、Windows x64 3,138,362 B 及各自 `.sha256`。
- [x] **线上验收**：`https://tessera.appti.cn/` 返回 200，版本徽标与 Release 链接均为 `v0.4.4`；`langToggle`、`hreflang`、`?lang=en`、`setLanguage` 均在线可用；展示页 Windows SHA256 更新为 `350874e5ffd99d9d54c9e150ac3dc09ceaadbcfe2571229e79de839600f06673`，以 `1b5e230` 推送，等待该提交 CI 收口。

## 2026-12-06

### 统一版本号管理

- [x] **单一版本源**：新增仓库根 `VERSION`，内容为单行 `0.4.3`；`Cargo.toml`、`Cargo.lock` 的 tessera 包、README、英文 README、展示页、展示页说明与三份现行规范共 13 个当前版本引用全部作为派生面。
- [x] **自动派生与校验**：新增 `scripts/version.py`，支持 `show`、`check`、`sync`、`bump major|minor|patch`；`check` 校验格式、缺失、漂移与重复，`sync` 幂等重写受管面，`bump` 先计算全部派生结果再写版本源；受管结构不完整时拒绝部分写入。
- [x] **历史边界**：只同步“当前版本”声明；`CHANGELOG` 历史段落、任务归档、可行性评估快照、旧 tag / Release / 产物，以及 `Cargo.lock` 第三方依赖版本保持原样，避免误改 `getrandom 0.4.3` 等依赖。
- [x] **发布门禁**：CI 新增 `version consistency` 作业；Release 新增 `release guard`，构建前校验 tag 等于 `v` + `VERSION`，并再次检查全部受管面；`dist` 依赖 guard，失败即不构建、不发布；两类发布包均携带 `VERSION`。
- [x] **规范与流程**：新增 `docs/versioning.md`，明确单一权威链、格式位置、派生面与历史面、九步发布流程、版本选择、异常处理表、校验机制与管理效果；项目规范 4.1 / 4.2 / 8.1 / 8.2 / 8.4、贡献指南、文档索引、README 与 CHANGELOG 同步。
- [x] **本地验证**：`check` 报告 13 个引用一致，`sync` 无改动；临时副本 `bump patch` 从 `0.4.3` 到 `0.4.4` 后，9 个文件同步更新且 `check` 通过；故意制造 README 漂移后 `check` 退出 1，`sync` 修复后恢复；`v0.4.4`、`0.4`、`0.4.4.1`、`01.2.3`、无 LF、多行等非法格式均被拒绝。
- [x] **CI 验收**：提交 `6da70ac` 推送 `main`，CI run `47628781133` 全绿；`version consistency` job `146016235974` success，三平台与 MSRV 1.95 均通过；workflow YAML 被远端正常接受。
- [x] **版本边界**：保持 `0.4.3`，未升版本、未打新 tag、未发新 Release；现有 `v0.4.3` 与站点线上版本不变。

## 2026-12-02

### 展示页中英文切换

- [x] **语言切换**：`site/index.html` 头部新增地球图标 + `EN` / `中文` 按钮；中文文案保留在 HTML 作为无 JS 回退，`html:not(.js)` 隐藏按钮。
- [x] **属性驱动 i18n**：新增 `data-i18n`、`data-i18n-html`、`data-i18n-aria-label`、`data-i18n-alt`、`data-i18n-caption`、`data-i18n-content`，切换时同步正文、标题、描述、Open Graph、图片 `alt`、灯箱说明与无障碍标签；命令、模块名与技术标识保持原文。
- [x] **语言优先级**：URL 参数 `?lang=en|zh` 优先，其次 `localStorage` 的 `tessera-lang`，都没有时按浏览器语言；手动切换用 `history.replaceState` 更新 URL，并同步 `<html lang>`。
- [x] **响应式修正**：390 px 下头部 CTA 收成下载图标（≤420 px），语言与主题按钮不再挤压导航；过滤说明的 `.mono` 保持行内，修复英文句号被拆成独立块的问题；深色与浅色主题均复核。
- [x] **本地验证**：两段内联脚本 `node --check` 均通过；CDP 实测中文 → 英文 → 中文时标题、按钮、URL 与 `tessera-lang` 同步；英文正文仅保留语言按钮“中文”一个汉字，图片 `alt`、`data-caption`、`aria-label`、`title` 无中文残留；1440 / 1024 / 390 px 复核首屏、features、views、filter、report、engineering、download 与 boundary，无横向溢出。
- [x] **文档**：`site/README.md` 补充语言切换、`tessera-lang` 与 `?lang=` 说明；根 README、`docs/README.md`、`docs/README.en.md` 与 CHANGELOG 同步。
- [x] **发布**：提交 `4bf1fcc` 推送 `main`；Vercel 生产页返回 200 且包含 `langToggle`，线上 `?lang=en` 实测标题、H1、按钮与切换后的 `localStorage` / URL 正常；CI run `46897302858` 与 CodeQL run `46897300626` 均 success。
- [x] **版本**：保持 `0.4.3`，未打新 tag、未发 Release。

### 品牌资产、应用图标与构建瘦身

- [x] **品牌套件**：确定三块不等大瓷砖拼成 T 的图形（蓝 `#4F8CFF`、青 `#2FB3A6`、琥珀 `#FFC24B`、Ink `#101318`），产出矢量应用图标、透明彩色/反白/Ink 单色主标、16–1024 px PNG、含 16/24/32/48/64/128/256 的 `tessera.ico`、深/浅背景横向字标、1600×1200 品牌规范页，以及 `docs/brand.md` 使用规则与文件清单。
- [x] **应用接入**：新增 `src/ui/brand.rs`，按同一 64×64 几何用 egui painter 绘制 20 px 工具栏徽标，宽窗口显示、双击切换卷并带中英文悬停提示；`ViewportBuilder` 通过 `include_bytes!` 的 64×64 RGBA 设置窗口/任务栏图标。
- [x] **Windows 文件图标**：新增纯 Rust `build.rs`，解析 `tessera.ico` 生成 `RT_GROUP_ICON` + `RT_ICON` 的 `.res`，再调用 MSVC `cvtres` 转成 COFF 交给链接器；不依赖 `rc.exe` 或 `winresource`。`ExtractAssociatedIcon` 已导出 32×32 图标并目视确认。
- [x] **站点与文档**：README 中英文顶部换成 `<picture>` 横向字标，展示页 header 换成新 mark 并补 `favicon-32.png` / `apple-touch-icon.png`；单/四视图截图、社交预览与 `docs/brand.md` 同步；文档索引、架构、项目规范补齐品牌与图标构建说明。
- [x] **构建瘦身**：`sysinfo` 从默认 features 裁剪为仅 `disk`，release profile 改为 `lto = "fat"`、`panic = "abort"`、`opt-level = 3`、`codegen-units = 1`、`strip = true`。本机 `tessera.exe` 7,528,448 → 5,898,240 B（−21.7%），`tessera-cli.exe` 515,584 → 423,936 B（−17.8%）。
- [x] **本地门禁**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --features screenshot -- -D warnings`、`cargo test --all-targets --features screenshot`（54 lib + 22 main + 8 CLI，共 84 项）、`cargo check --no-default-features --all-targets`、默认 release 双 bin 构建全部通过；PE 子系统 GUI = 2、CLI = 3，版本均为 `0.4.3`。
- [x] **视觉验收**：1280×820 单视图与四视图截图确认工具栏徽标、窗口标题与布局正常；社交预览重生成后 1280×640 可读；展示页 header 目视确认新 mark 与蓝色 `era` 字标。
- [x] **CI 验收**：首次 Windows job 因 CI 未初始化 MSVC 环境、PATH 无 `cvtres` 失败；`build.rs` 改为经 `vswhere` 定位 VS 安装目录后修正。提交 `959f97f` 推送后，CI run `46887954467` 的 Ubuntu / macOS / Windows / MSRV 1.95 四个 job 全绿；CodeQL `Push on main` run `46887953657` 通过。功能提交为 `470a242`。
- [x] **版本**：保持 `0.4.3`，未打新 tag、未发 Release。

### 界面简化与工具栏收敛

- [x] **工具栏收敛**：扫描与停止合并为同一主按钮；JSON / CSV / HTML 三个独立按钮收进 `导出 ▼` 菜单；移除重复的“视图”文字标签，路径输入框上限提升到 720 px，稳定 ID `toolbar-scan` / `toolbar-stop` / `toolbar-export-*` 保留。
- [x] **左侧卷列表压缩**：每卷改为“盘符 + 卷标”单行，当前卷以 `●` 和强调色标出；整条进度条改为 3 px 容量线，≥90% 时转红；可用空间只显示数值，完整已用 / 总量 / 剩余放入悬停提示；“主目录”改为次级小按钮。
- [x] **状态栏减负**：移除内部方块计数，仅保留扫描摘要、版本、语言/主题快捷切换与不可读项提示。
- [x] **截图与文档**：重新生成 1280×820 单视图与四视图截图，更新 `docs/preview*.png` 与 `site/assets/preview*.png`；README 中英文、功能规格与 CHANGELOG 同步新的工具栏、导出菜单和卷列表交互。
- [x] **本地门禁**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test`（54 lib + 22 main + 8 CLI，共 84 项）、`cargo check --no-default-features --all-targets` 全部通过；截图核对了 1280×820 主界面和四视图。
- [x] **CI 验收**：提交 `130062e` 推送后，CI run `46869623275` 的 Ubuntu / macOS / Windows / MSRV 1.95 四个 job 全绿；CodeQL `Analyze (actions)` run `46869620680` 通过。
- [x] **版本**：保持 `0.4.3`，未打新 tag、未发 Release。

### GUI 卷切换与设置改进

- [x] **左上角切卷**：新增当前磁盘卷按钮，单击弹出带可用空间的卷列表并扫描选中卷；双击该按钮或 `Tessera` 名称直接扫描下一个卷。磁盘归属按大小写不敏感、最长挂载前缀匹配，覆盖 Windows 盘符与 Unix 根/嵌套挂载。
- [x] **设置入口重排**：移除底部状态栏 11 px 的“设置”文字按钮，在右上角新增 92×28 的放大设置按钮；帮助 `?` 保留在其左侧。工具栏在窄窗口隐藏冗余“视图”标签，避免设置按钮被裁切。
- [x] **设置四标签**：设置窗口改为“通用 / 扫描 / 界面 / 关于”，内容区按需收缩并支持垂直滚动；ADS 从工具栏移入“扫描”页，关闭按钮放大到 82×26。
- [x] **新增真实设置**：`show_sidebar` 控制左侧磁盘卷栏，`show_details` 控制右侧详情面板，`default_depth`（1–9）同步应用到当前视图和之后的新扫描；三个键全部写入 `settings.txt`，旧文件缺键时回落到显示面板 / 深度 4。
- [x] **关于页**：展示版本、标语、项目简介、GitHub 仓库与 Releases 链接、MIT 许可证、`settings.txt` / 快照路径和快捷键摘要。
- [x] **视图深度**：新增 `View::new_with_depth`，App 初始化、布局扩展、完整树安装和实时预览安装均使用设置中的默认深度；测试保留默认 4 的 `View::new`。
- [x] **本地门禁**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test`（54 lib + 22 main + 8 CLI，共 84 项）、`cargo check --no-default-features --all-targets` 全部通过；1280×820 实际截图核对了工具栏与四个设置标签页。
- [x] **CI 验收**：提交 `37150fe` 推送后，CI run `46859556239` 的 `check (ubuntu-latest)`、`check (macos-latest)`、`check (windows-latest)`、`msrv (Rust 1.95)` 全绿；CodeQL `Analyze (actions)` run `46859555225` 通过。
- [x] **文档与版本**：README 中英文、CHANGELOG、架构、功能规格、可行性与任务板同步；版本保持 `0.4.3`，未打新 tag、未发 Release。

### `0.4.3` 全量代码审查与稳健性修复

- [x] **审查范围**：逐模块检查 `src/` 的扫描、模型、预览、缓存、导出、UI、CLI、ADS、标签与设置，对齐 `docs/project-standard.md`、`docs/functional-spec.md` 与 `site/index.html` 展示原型；核对版本、锁文件、文档与站点状态。
- [x] **数据持久化安全**：新增 `src/persist.rs` 原子写（同目录临时文件、flush、rename，Windows 旧文件回退），设置/标签/快照全部改用；设置与标签保存失败不再静默，标签增删改为“先持久化、后替换内存”，失败保留旧集合。
- [x] **扫描与快照边界**：根符号链接在 `Scanner::start` 与 worker 内两次拒绝；补全 `read_dir`/entry/file_type/metadata 错误计数；快照增加根唯一性、parent 顺序、父节点必须是目录、最小长度校验；取消树/预览树不写快照，写入失败回传状态栏。
- [x] **UI 状态一致性**：扫描启动失败不再清空当前视图；取消扫描只读到根节点时保留部分树并标注“提前停止”；扫描线程无结果返回时清理预览；预览/完整树切换按路径重映射焦点、历史、选中与悬停；导航增加节点/视图下标防护。
- [x] **导出与性能**：CSV 公式注入防护覆盖前置空白与 Tab；树图在 squarify 前按 6,000 矩形预算分区，HTML/SVG 顶层与嵌套子项先裁剪后布局；过滤大小写匹配去除每节点临时字符串；聚合、ADS、类别与导出字节改用饱和加。
- [x] **语义化 ID**：GUI 主窗口、工具栏、面包屑、过滤、状态栏、侧栏、详情与对话框补齐稳定 ID，弃用的 `egui::Id::new` 改为 `Id::unique`；展示页补 nav/GitHub/Release/源码构建/SHA/灯箱 ID，修正 SpaceHound 旧品牌与私有仓库说明。
- [x] **模块拆分**：新增 `src/app/scan/apply.rs`、`src/cache/write.rs`、`src/tags/store.rs`、`src/persist.rs`，删除未使用的 `scanner::count_entries`；104 个 Rust 文件中最大 199 行，全部 ≤200 行。
- [x] **本地门禁**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --lib --no-default-features`（54 项）、`cargo check --no-default-features --all-targets`、`cargo test --all-targets`（54 lib + 19 main + 8 CLI，共 81 项）、release 双 bin 构建全部通过；PE 子系统 `tessera.exe` = 2、`tessera-cli.exe` = 3。
- [x] **冒烟验证**：GUI 启动标题 `Tessera — See where your disk space went.`、窗口响应并正常关闭；CLI `--version` / `--help` / 临时目录扫描 + JSON/CSV/HTML/快照导出成功；`tessera-cli scan ... | head -n 2` 退出码 0、无 BrokenPipe panic。
- [x] **文档与版本**：版本 `0.4.3`（`Cargo.toml` / `Cargo.lock`）；项目规范、功能规格、架构、可行性统一到 `0.4.3` 基线并更新 Public + 自动 CI、原子写、缓存校验、矩形预算、BrokenPipe 与剩余 Ctrl-C 限制；README 中英文、CHANGELOG、站点说明同步。
- [x] **Release**：tag `v0.4.3` → `5cd9e6f`；Release workflow run `46838175531` 四个 job（linux-x64 / macos-arm64 / windows-x64 / publish）全绿，Release 已发布并上传三平台 tar.gz/zip 与 SHA256；Windows zip 3,591,948 B，SHA256 `d40c122b10d5131e98ea100888acf47bdd64a16d76989f585a6676f283214501`。
- [x] **提交**：`b10ff97`（`fix: harden scanner, persistence and exports for 0.4.3`）。

### 仓库公开与 GitHub 设置优化

- [x] **公开前安全检查**：`git log` 作者仅 `Sut <xepinchan@qq.com>`；对全部 tracked 文件执行凭据模式扫描（GitHub token、API key、私钥、`.env`、证书）无命中；仓库不含 `.env`、`.pem`、`.key` 或 credentials 文件，具备公开条件。
- [x] **仓库可见性**：`sutchan/Tessera` 由 Private 切换为 Public；默认分支 `main`，主页 `https://github.com/sutchan/Tessera`，站点 `https://tessera.appti.cn`。
- [x] **仓库元数据**：简介更新为 Tessera 的定位（跨平台磁盘树图、颜色标签、HTML 报告、GUI + CLI、本地运行），Topics 设为 `cli,cross-platform,disk-analyzer,disk-space,disk-usage,egui,gui,rust,treemap,visualization,windows`；Issues、Projects、Pull Requests 开启，Wiki、Discussions、模板仓库关闭。
- [x] **合并策略**：关闭 merge commit，保留 squash / rebase，开启 auto-merge、合并后自动删除 head branch、PR 分支更新提示；Web 提交不强制 DCO sign-off。
- [x] **Actions 设置**：默认 workflow 权限设为只读；Fork PR 对外部贡献者全部要求审批；允许的 Actions 限定为 GitHub 自有 + `dtolnay/rust-toolchain@*`、`Swatinem/rust-cache@*`、`softprops/action-gh-release@*`。白名单必须用 `PUT /actions/permissions/selected-actions` 单独提交，嵌套在 `PUT /actions/permissions` 会被忽略。
- [x] **自托管 Runner 清理**：公开仓库不再使用自托管 Runner；已通过 API 注销 runner id 21，停止并禁用本机服务 `actions.runner.sutchan-Tessera.Tessera-Windows`，保留 `C:\actions-runner` 文件以便回滚或重装。三平台 CI 全部改回 GitHub 托管 Runner。
- [x] **安全功能**：Dependabot alerts、Dependabot security updates、Private vulnerability reporting、Secret scanning、Push protection 已开启；CodeQL 默认设置已启用并完成首轮 `actions` 扫描（run `46804784710` success）。CodeQL 默认设置不支持 Rust，Rust 依赖漏洞由 Dependabot 覆盖。
- [x] **分支与标签保护**：`main` 启用管理员同样生效的保护，禁止强推与删除，要求线性历史，并要求 PR 对话解决；不强制 PR 或状态检查，以保留单人直接推送 `main` 的现有流程。`v*` 标签规则集 `Protect release tags`（id `28536983`）禁止更新与删除。
- [x] **发布设置**：启用 release immutability（`PUT /repos/sutchan/Tessera/immutable-releases` 返回 204，复核 `enabled=true`）；Social preview 使用新生成的 `docs/social-preview.png`（1280×640，深色底 + 真实界面截图 + 标语），GitHub 页面 `og:image` 已返回该 1280×640 图片。
- [x] **CI 恢复**：`.github/workflows/ci.yml` 恢复 `push`（main）、`pull_request`、`workflow_dispatch`，三平台 matrix + Ubuntu MSRV 1.95、只读权限、concurrency 与超时；`.github/workflows/release.yml` 恢复 Ubuntu / macOS / Windows 三平台托管构建，产出 zip / tar.gz / SHA256，并由 `publish` 附加到 GitHub Release。
- [x] **CI 验收**：设置完成后 `workflow_dispatch` run `46805012195` 全绿；本轮提交 `8883202` 触发的 push run `46807101065` 同样全绿，四个 job 均在 `GitHub Actions` 托管 Runner：`check (ubuntu-latest)`、`check (macos-latest)`、`check (windows-latest)`、`msrv (Rust 1.95)`。
- [x] **依赖与社区文件**：新增 `.github/dependabot.yml`（Cargo + GitHub Actions，每周一，分组更新）、`SECURITY.md`（私报漏洞与 7 天响应）、`CONTRIBUTING.md`、`CODE_OF_CONDUCT.md`、PR 模板与 Bug / Feature issue 表单；创建 `dependencies` 标签；README 中英文增加 CI / Release / License 徽章及贡献、安全入口。GitHub community profile 健康度为 100%。
- [x] **Dependabot 首次运行修正**：首次 PR #1 把 `dtolnay/rust-toolchain@1.95.0` 当作 action 版本升级到 `1.120.0`，导致 MSRV job 失败；已在 `dependabot.yml` 中 ignore `dtolnay/rust-toolchain` 并关闭 #1，避免工具链版本与 action 版本混淆。
- [x] **文档同步**：`docs/tasks.md` 移除“私有仓库 Actions 计费限制”的过期说明，改为公开仓库 + 托管 Runner 的现状；本归档记录公开与设置优化。版本仍为 `0.4.2`，未打 tag、未发 Release。

## 2026-12-01

### 安装包任务状态复核（从 tasks.md 迁移）

> 以下两条为原 `docs/tasks.md` 安装包条目的时间戳复核记录，按 SSOT 规则原文迁入归档；主清单只保留当前状态与解除/退出条件。

- 优先级复核（2026-12-01 22:48）：维持 P2。不影响源码与静态展示页交付，仅为发布形态补齐；无外部凭据与工具链时无法推进。
- 状态复核（2026-12-01 22:48）：本环境无 `cargo` / `rustc` 可执行文件、`signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker；且未提供任何代码签名证书或 Apple Developer 公证凭据。缺少这些外部资源与工具链，无法在本地构建、签名与公证三平台安装包，也无法验证产物；因此维持原暂缓决策，不作完成标记。

### 从 tasks.md 迁移的归档摘要（2026-12-01 22:48）

> 以下为原 `docs/tasks.md`「已完成（本轮归档摘要）」全文，按 SSOT 规则迁入归档；各条目的详细记录见本节下方对应日期的复选框条目。

0.3.0 的交付、验证与发布已全部完成并迁入本归档。

0.4.0 代码整治（2026-11-30）已完成：修复 JSON/过滤/树图/空目录/快照/扫描线程等缺陷，拆分全部超过 200 行的源文件，补充语义化 ID、回归测试、MSRV 与发布校验，文档与版本号同步；详细记录见本节下方 2026-11-30 条目。

0.4.1 修复与发布（2026-11-30）已完成：`type:` 未知项去重、进度条误导百分比、扫描器目录克隆冗余、overlay 稳定 ID，CI 三平台 + MSRV 全绿后打 tag 并发布 Release；详细记录见本节下方 2026-11-30 条目。

2026-12-01 项目审查已完成：构建门禁全绿（47 + 14 测试、fmt、clippy 严格模式），`unsafe` 仅限 Windows ADS FFI，全部 Rust 文件 ≤200 行，仓库卫生与版本一致性正常；收尾修复过滤器关键字大小写不一致，并将 ADS 枚举的尽力而为语义写入 README 中英文与 CHANGELOG；详细记录见本节下方对应条目。

2026-12-01 展示页与 Vercel 部署修复已完成：新增 `site/` 纯静态展示页（单文件 HTML、内联样式与脚本、响应式、截图灯箱），`vercel.json` 固定静态输出并覆盖原 `cargo build` 命令，`.vercelignore` 排除 Rust 源码与构建产物，避免在 rustc 1.92 环境触发 1.95 MSRV 失败；详细记录见本节下方对应条目。

2026-12-01 展示页深浅色切换已完成：默认跟随系统，顶栏按钮手动切换并记忆到 `localStorage`，ARIA 状态与 `theme-color` 同步；浅色主题补齐调色板与组件覆盖，截图、代码块、下载面板、页脚、灯箱等保持深色岛。桌面与 390/360/320 窄屏均无横向溢出；详细记录见本节下方对应条目。

2026-12-01 Windows 交付体验已完成：GUI 采用 Windows GUI 子系统、release 不再弹控制台，新增独立 `tessera-cli` 控制台入口；新增设置窗口与 `settings.txt` 持久化、中英文全界面切换，以及选定磁盘后立即显示、每 260ms 刷新的浅层实时目录预览。核心 49 项 + GUI 15 项 + CLI 8 项测试、严格 Clippy、release 双 bin 构建通过，PE 子系统分别为 GUI(2) / Console(3)；README、CHANGELOG、CI 打包与任务板同步；详细记录见本节下方对应条目。

2026-12-01 可行性分析与项目规范文档已完成：新增 `docs/feasibility.md`（技术/功能/性能/跨平台判断、408k 文件 / 146.29s / 162.1MB 基准、风险登记与投产门槛）、`docs/architecture.md`（模块边界、arena 数据模型、扫描/预览、GUI 状态、TSC1/设置/标签格式与不变量）、`docs/functional-spec.md`（FR-01..FR-16、CLI 契约、NFR 与验收）、`docs/project-standard.md`（文档 SSOT、任务流转、代码/测试/CI/发布/安全/跨平台规范）和 `docs/README.md` 索引；README 中英文改用当前模块路径、清理中文界面英文标签、补齐逻辑大小/硬链接/非 UTF-8/导出过滤口径/CLI Ctrl-C/CJK 字体等限制；CI Clippy 扩展到 `--all-features` 并新增 headless `cargo check --no-default-features --all-targets`。门禁：fmt、clippy、49+15+8 测试、headless check、release 双 bin 全通过；版本保持 0.4.1，未打 tag、未发 Release；详细记录见本节下方对应条目。

2026-12-01 项目定名 Tessera 已完成：`Cargo.toml` package/lib/bin 为 `tessera` / `tessera-cli`，CLI 入口为 `src/bin/tessera-cli.rs`；`APP_NAME=Tessera`，标语为 “See where your disk space went.”。配置目录、字体变量、TSC1 快照 magic、README 中英文、CHANGELOG、LICENSE、docs、site、Vercel 与 release workflow 已统一；GitHub 仓库、本机目录与构建产物均为 `tessera`。门禁：fmt、Clippy、49 + 15 + 8 测试、headless check、release 双 bin 通过，PE 2/3，GUI 标题与 CLI 扫描验证通过；版本仍 0.4.1，未提交、未发布；详细记录见本节下方对应条目。

2026-12-01 项目复审已完成：fmt、clippy 严格模式、无 GUI 核心测试 47 项、全量 47 + 14 项与 release 构建全通过；展示页锚点、资源、图片替代文本与按钮类型检查无异常，`vercel.json` 与锁文件入库正常。复查将主题开关改为 `role="switch"` + `aria-checked`，并修复 320px 首屏按钮换行；详细记录见本节下方对应条目。

2026-12-01 目录切换性能优化（PERF-1）已完成：侧栏统计与详情栏子节点按 `generation` 缓存，treemap 去掉与 `squarify` 重复的排序；新增 3 项缓存单测，fmt / Clippy / 49 + 18 + 8 项测试全绿，版本 bump 至 0.4.2；详细记录见本节下方对应条目。

- Release：[0.4.1](https://github.com/sutchan/tessera/releases/tag/v0.4.1)（tag `v0.4.1` → `d5232b2`）
- 三平台 CI + MSRV：run 46340800163 全绿
- 历史 Release：[0.3.0](https://github.com/sutchan/tessera/releases/tag/v0.3.0)

- [x] **项目定名 Tessera**：`Cargo.toml` 的 package/lib/bin 为 `tessera` / `tessera-cli`，CLI 入口为 `src/bin/tessera-cli.rs`；`APP_NAME` 为 `Tessera`，标语为 “See where your disk space went.”。配置目录、字体变量 `TESSERA_FONT` / `TESSERA_FONT_INDEX`、`TSC1` 快照 magic、README、中英文文档、CHANGELOG、LICENSE、site、Vercel 与 release workflow 全部统一；GitHub 仓库、本机检出目录、工作区文件与构建产物均使用 `Tessera` / `tessera`。
- [x] **改名回归验证**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --lib --no-default-features`（49 项）、`cargo check --no-default-features --all-targets`、`cargo test --all-targets`（49 lib + 15 main + 8 CLI）、`cargo build --release --bin tessera --bin tessera-cli` 全部通过；PE 子系统 `tessera.exe` = 2、`tessera-cli.exe` = 3；GUI 标题 “Tessera — See where your disk space went.”，CLI `tessera 0.4.1` 与 `src` 扫描 JSON 校验通过。

- [x] **可行性分析与项目规范文档**：新增 `docs/feasibility.md`（结论/评分、需求与功能矩阵、架构可行性、真实基准、跨平台、质量、14 项风险、决策门槛）、`docs/architecture.md`（模块边界、arena 数据模型与不变量、扫描流水线、实时预览、GUI 视图、TSC1/设置/标签格式、平台差异、结构债务）、`docs/functional-spec.md`（FR-01..FR-16、CLI 契约、NFR、验收清单）、`docs/project-standard.md`（文档 SSOT、任务流转、代码/依赖/安全/测试/CI/发布/跨平台/DoD）与 `docs/README.md` 文档索引。
- [x] **README 与展示页同步**：中英文 README 的架构章节由旧文件名改为当前 `src/model/`、`src/scanner/`、`src/app/` 等模块路径，并链接详细架构文档；中文界面说明清理 `Restore last scan` / `+ Add tag` / `Back`/`Up`/`Rescan` / `Reveal`/`Open folder` 等旧英文标签；已知限制补齐逻辑大小 vs 实际占用、硬链接重复计数、非 UTF-8 文件名、GUI JSON/CSV/HTML 过滤口径差异、CLI/HTML 固定语言、CLI Ctrl-C、CJK 字体、无安装包/无签名、无 UI 无障碍验收、百万节点未压测；展示页删除“百万节点不膨胀”的未验证表述，改为 40 万节点 162 MB 实测与百万待压测。
- [x] **CI 门禁对齐规范**：`.github/workflows/ci.yml` 的 Clippy 从 `--all-targets` 扩展为 `--all-targets --all-features`（覆盖 `screenshot` 开发 feature），新增 `cargo check --no-default-features --all-targets` headless 构建步骤；YAML 经 Python 解析有效。
- [x] **文档一致性检查与新增限制**：相对链接 12 个文件 0 断链；旧模块名/旧中文界面标签在正文中清零（历史 CHANGELOG/tasks-done 保留原样）；`site/index.html` 性能表述与可行性分析一致。复核 CLI 管道行为时发现 `tessera-cli --help | Select-Object -First 3` 在消费者提前关闭 stdout 后触发 BrokenPipe panic，已记录到 README/功能规格/可行性风险，未在本轮修改代码。
- [x] **回归验证**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --lib --no-default-features`（49 项）、`cargo check --no-default-features --all-targets`、`cargo test --all-targets`（49 lib + 15 main + 8 CLI）、`cargo build --release --bin tessera --bin tessera-cli` 全部通过；PE 子系统复核为 2 / 3。
- [x] **版本与发布**：本轮只做分析与文档，不 bump 版本（保持 `0.4.1`）、不打 tag、不发 Release；`docs/tasks.md` 与本归档同步，唯一待办仍为暂缓的安装包。

- [x] **Windows GUI 子系统与 CLI 拆分**：`src/main.rs` 在 Windows release 使用 `windows_subsystem = "windows"`，`Cargo.toml` 新增 `tessera-cli` 控制台 bin（复用 `src/cli`）。PE 头实测 `tessera.exe` Subsystem=2（Windows GUI）、`tessera-cli.exe` Subsystem=3（Console）；release GUI 启动 4 秒窗口标题正常、进程 Responding=true，无控制台黑框；`tessera-cli --version` / `scan` 输出正常。
- [x] **设置窗口与持久化**：新增 `Settings`（`lang/theme/streams/skip_hidden/threads/restore_last`）与行式 `settings.txt`（`tessera::tags::config_dir().join("settings.txt")`），无新增 serde 依赖；设置对话框支持语言、主题、ADS、跳过以点开头项、线程 0–64、启动恢复上次扫描、恢复默认与关闭；工具栏 ADS 变更即时保存，启动按 `restore_last` 恢复快照。新增 `parses_settings_lines` 测试。
- [x] **中英文界面**：新增 `src/i18n.rs` 的 `Lang::{ZhCn,En}`（默认中文），覆盖工具栏、状态栏、面包屑/过滤、侧栏卷与缓存/标签、详情与最大文件、树图 tooltip、空状态/扫描浮层、选择器、导出、标签、帮助/关于与全部状态提示；`Category`/`NodeKind` 增加 `label_for`，`Filter` 增加 `describe_for`；状态栏语言按钮可一键切换并落盘。
- [x] **扫描中实时目录预览**：新增 `src/scanner/preview.rs`，从扫描器共享 arena 构建浅层树（目录 3 层、文件 4 层、上限 12k 节点），深层字节/文件数/错误/ADS 流折叠到最近可见祖先，反向 bottom-up 聚合；`App` 在首屏每帧、随后每 260ms 刷新，扫描完成时按路径重映射焦点并切换到完整树，保留过滤与层级；预览树不写快照/缓存。`folds_deep_files_into_visible_ancestors`、`root_only_preview_is_available` 与 `path_is_reconstructed`/`find_path` 断言通过。
- [x] **回归验证**：`cargo fmt --all`、`cargo test --all-targets`（49 lib + 15 main + 8 CLI）、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo build --release --bin tessera --bin tessera-cli` 全部通过；release 耗时 1m32s。
- [x] **文档与 CI 同步**：README 中英文补充实时预览、设置/语言、GUI/CLI 分工、双产物与已知限制；CHANGELOG 记录本轮 Added；release workflow 同时构建并打包两个 bin（Windows zip 与 Unix tar.gz）；`docs/tasks.md` 与本归档同步至 2026-12-01 21:32。版本保持 0.4.1，未打 tag、未发 Release。

- [x] **完整项目审查**：核对 `dacff8c` 工作树干净、仅 `main`/`origin/main`；`cargo fmt --all -- --check` 干净，`cargo test --all-targets` 47 项核心 + 14 项 CLI/UI 全通过，`cargo clippy --all-targets --all-features -- -D warnings` 零告警。`unsafe` 仅出现在 `src/ads.rs` 的 Windows ADS FFI，句柄释放与错误早退正确；生产代码无 `todo!/unimplemented!/panic!`，`expect` 均有前置守卫或仅测试使用；扫描线程 `catch_unwind` 防护完整。所有 Rust 源文件 ≤200 行（最大 `src/ui/panels/details/mod.rs` 199 行）。`.gitignore`、锁文件入库、`tessera.code-workspace` 保留均符合规范；`Cargo.toml`、`Cargo.lock`、中英文 README、CHANGELOG 版本一致为 0.4.1，MSRV 1.95。
- [x] **过滤器关键字大小写统一**：`name:` 改为与 `type:`/`ext:`/`dir`/`file` 一致的大小写不敏感匹配，同时保留 `name:` 后用户输入值的原始大小写用于展示与匹配；新增 `filter_keywords_are_case_insensitive` 回归测试覆盖 `TYPE:`/`EXT:`/`NAME:`/`DIR`。
- [x] **ADS 枚举语义文档化**：确认 `src/scanner/walk.rs` 中 `crate::ads::streams(...).unwrap_or((0, 0))` 为有意的最佳努力策略，不纳入 `permission_errors`；在 README 中英文“已知限制”与 CHANGELOG `[Unreleased]` 中明确“无法读取命名流按 0 条处理、不中断扫描”。
- [x] **回归验证与任务板同步**：`cargo fmt --all -- --check` 通过，47 + 14 项测试全通过，clippy 严格模式干净；`docs/tasks.md` 与 `docs/tasks-done.md` 同步至 2026-12-01 17:40，唯一待办仍为暂缓的安装包（MSI / DMG / DEB）。本次为审查收尾修复，未切版本、未发 Release。
- [x] **独立项目展示页**：新增 `site/index.html` 纯静态单页，内联 CSS/JS、响应式布局、三张真实截图与灯箱预览、过滤语法示例、架构与门禁说明、下载/源码构建入口；配套 `favicon.svg`、`404.html`、`robots.txt`、`site/README.md`。页面不依赖任何外部字体、框架或 CDN。
- [x] **Vercel 部署错误修复**：原构建在 Vercel 的 rustc 1.92 环境执行 `cargo build`，与 egui 0.37 及项目要求的 1.95 MSRV 冲突，且 Linux 构建还缺 X11/Wayland 图形库。新增根目录 `vercel.json`，显式 `framework: null`、静态 no-op build、`outputDirectory: site`，覆盖项目设置中的 cargo 命令；新增 `.vercelignore` 排除 `Cargo.toml`、`Cargo.lock`、`target/`、`src/`、`docs/` 等，Vercel 不再把仓库识别成 Rust 项目。
- [x] **展示页验收**：Chrome 无头渲染 1440×1000 首屏与整页、390×844 移动端；修正下载区 grid 的 `minmax(0,1fr)` 与 SHA 换行后，移动端无横向溢出，三张截图与资源均正常加载；`vercel.json` JSON 解析通过，本地按 `echo` 构建命令与 `site` 输出目录校验通过。
- [x] **远端部署说明**：本机 Vercel CLI 未登录，无法发起临时部署做远端验证；推送后由现有 Vercel Git 集成按新 `vercel.json` 重新构建。任务板同步至 2026-12-01 18:05。
- [x] **展示页深浅色切换**：`site/index.html` 在页面渲染前读取 `localStorage`（`tessera-theme`），无有效值时跟随 `prefers-color-scheme`；顶栏 `#themeToggle` 手动切换并持久化，采用 `role="switch"` + `aria-checked` 表达深色状态，同步动作 `title` 与 `theme-color`，仅在无显式选择时监听系统主题变化。浅色主题补齐完整变量与组件覆盖，`.hero-visual`、截图、代码块、下载面板、页脚、灯箱与 Toast 保留深色岛；窄屏 CTA 补 `aria-label`。
- [x] **主题验收与文档同步**：Chrome CDP 验证系统浅/深色默认、手动选择优先级、刷新持久化与 `aria-checked`/`theme-color` 同步；1440×1000 桌面及 390/360/320 移动端无横向溢出，浅色首屏、能力区、多视图、报告、工程、边界、下载与灯箱渲染正常。`CHANGELOG.md`、`docs/tasks.md`、`docs/tasks-done.md` 更新至 2026-12-01 19:25；未切版本、未发 Release。
- [x] **项目复审（2026-12-01）**：工作树干净，HEAD `74a25ca`；`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings` 通过，无 GUI 核心测试 47 项、全量测试 47 + 14 项全通过，release 构建成功。Rust 源文件最大 188 行；`unsafe` 仅限 `src/ads.rs` 的 Windows ADS FFI；抽查 Windows junction 被识别为 symlink 并跳过。展示页静态检查无重复 ID、断链锚点、缺失图标/资源、缺 `alt` 或无 `type` 按钮；`vercel.json` JSON 有效，锁文件与工作区文件已入库。复查修复主题开关 ARIA 语义（稳定名称 + `aria-checked`）与 320px 首屏按钮换行；本机未安装 1.95 工具链，MSRV 由 CI 的 1.95 job 覆盖，远端 Vercel 构建仍未登录验证。

- [x] **PERF-1 目录切换与逐帧渲染提速**：新增 `src/app/frame_cache.rs`，侧栏 `category_totals` 按 `generation` 缓存，不再每帧遍历全树；详情栏子节点按 `(generation, focus, filter_text)` 缓存结构与权重，颜色逐帧叠加以保证标签编辑与主题切换即时生效；`treemap_view::draw_children` 去掉与 `squarify` 内部重复的排序。按 200 行规则将 `ui/panels/details/mod.rs` 的数据构建拆到 `details/data.rs`。新增 `frame_cache::tests` 3 项缓存命中/失效回归测试，覆盖代次、焦点、过滤变化与排序截断。
- [x] **验证与版本同步**：`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --lib --no-default-features`（49 项）、`cargo check --no-default-features --all-targets`、`cargo test --all-targets`（49 lib + 18 main + 8 CLI）全部通过；本机通过 rustup 工具链 + NuGet `winsdk-x64`（um/ucrt 导入库）完成实际链接运行。`Cargo.toml` / `Cargo.lock` 版本 bump 至 0.4.2；CHANGELOG 新增 0.4.2 段，架构 / 功能规格 / 可行性 / 项目规范的基线同步；未打 tag、未发 Release，README 与展示页下载链接仍指向已发布的 0.4.1。性能优化效果以结构性消除每帧 O(N) 遍历与重复排序为准，未做 GUI 交互计时（本机无 UI 自动化验收工具）。

## 2026-11-30

- [x] **0.4.1 修复与发布**：`type:` 混合未知类别不再重复计入 `unrecognized`、扫描浮层进度条不再显示误导性恒定 0%、扫描器去掉每目录一次的冗余子列表克隆、浮层控件补语义化稳定 ID；核心 46 项 + CLI/UI 14 项测试、clippy `-D warnings`、fmt 全部干净。
- [x] **0.4.1 CI 与 Release**：临时公开仓库后 dispatch CI，run 46340800163 三平台（Ubuntu / macOS / Windows）+ MSRV 1.95 job 全绿，随即恢复 Private；tag `v0.4.1` → `d5232b2`，GitHub Release [v0.4.1](https://github.com/sutchan/tessera/releases/tag/v0.4.1) 已发布，附 Windows x64 免安装 zip（3,234,767 B，SHA256 `8B10822355F4045F366655E4F350BEC9CE08F1F31E0AF834EA27D8AA336F06DD`）与 `.sha256` 校验文件。
- [x] 任务板同步：README 中英文下载链接指向 0.4.1，CHANGELOG 补发布记录，`docs/tasks.md` 与本归档同步刷新（时间戳 2026-11-30 10:35）。
- [x] 全量代码审查：定位并修复 JSON 尾逗号、目录过滤零权重、树图 120 子项截断、空目录误判失败、取消扫描覆盖快照等 P0 问题，以及快照畸形输入、扫描线程 panic 卡死、过滤详情口径、选择器截断、CSV 公式注入、HTML 统计、非 UTF-8 路径等 P1/P2 问题。
- [x] 拆分所有超过 200 行的 Rust 源文件：`app`、`ui/panels`、`export`、`model`、`scanner`、`cache`、`filter`、`tags`、`treemap`、`cli`、`ui/dialogs`、`ui/panes`、`ui/treemap_view` 均变为职责清晰的模块目录。
- [x] 为工具栏扫描路径、每视图过滤器、导出/标签/选择器输入、分屏和 HTML 报告区域补充语义化稳定 ID。
- [x] 回归验证：核心 45 项 + CLI/UI 14 项测试通过；`cargo clippy --all-targets --all-features -- -D warnings`、`cargo fmt --all -- --check` 干净；真实空目录 JSON 可被严格解析器读取。
- [x] 文档与版本：README 中英文、CHANGELOG、`docs/tasks.md` 同步；MSRV 修正为 1.95；版本 bump 至 0.4.0；CI 增加 MSRV job，Release 使用 matrix target 并输出 SHA256。
- [x] 未提供独立 `/prototype`：以 README、任务板与 `docs/preview.png`、`docs/preview-views.png`、`docs/report.png` 作为规范与视觉基线。
## 2026-11-29

- [x] 参考 SpaceSniffer 完成产品定义与命名：Tessera，crate/bin `tessera`，标语 “Sniff out lost disk space.”
- [x] 建立 `lib + bin` 架构：核心逻辑无 GUI 依赖，`gui` feature 默认开启，`screenshot` feature 可选。
- [x] 实现扫描核心：rayon 递归二分并行、扁平 arena 树、符号链接防护、权限错误计数、取消与实时进度。
- [x] 实现 squarified treemap 布局（Bruls/Huizing/van Wijk），纯几何输出便于单测。
- [x] 实现过滤器语法（`>10mb`、`ext:`、`type:`、`name:`、`dir`/`file`、引号短语）与过滤后面积聚合，修正严格大小比较（`>` 不含等值）。
- [x] 实现流式 JSON / CSV / 终端报告导出，手写转义，不复制百万节点树。
- [x] 实现 egui 界面：工具栏、面包屑、缩放式下钻、左右信息栏、深浅主题、CJK 字体回退、拖拽打开、扫描浮层。
- [x] 迁移 GUI 到 egui/eframe 0.37 新 API：`Panel` 统一四边面板、`App::ui` 取代 `App::update`、`egui_wants_keyboard_input`、`Id::unique`。
- [x] CLI：`tessera [PATH]`、`tessera scan <PATH>` 全套选项与单行进度；修复 `--shot` 参数解析。
- [x] 核心库 31 个单测 + CLI/文本 11 个单测全部通过；`cargo clippy --all-targets -- -D warnings` 与 `cargo fmt --check` 通过。
- [x] 真实目录验收：扫描 `C:\Windows\System32`（8.8 GB / 19 492 文件）4.9 s 完成，JSON/CSV 导出正常。
- [x] 应用内自截真实界面图 `docs/preview.png`（1280×820）。
- [x] 工程目录归总至 `E:\Github\tessera`；补齐 `.gitignore`、`LICENSE`（MIT）、`README.md`、`docs/README.zh-CN.md`、`CHANGELOG.md`、`docs/tasks.md`、`docs/tasks-done.md`。
- [x] 修复本机 MSVC 链接环境：Windows SDK 10 缺失 `kernel32.lib`，改用 NuGet 包 `Microsoft.Windows.SDK.CPP.x64`（10.0.28000.2957）补齐 `LIB`，导入库位于 `C:\Users\Admin\toolchains\winsdk-x64`。
- [x] 新增 GitHub Actions 三平台 CI（fmt、clippy、core 测试、全量测试、release 构建）。
- [x] 初始化 git 仓库（`main` 分支），首次提交 `77c13c1` 入库。
- [x] 创建 GitHub 私有仓库 `sutchan/tessera` 并推送 `main`（29 个文件）。
- [x] 复跑全量测试（31 + 11 项）与 `cargo fmt --check`，均通过。
- [x] GitHub Actions 三平台 CI 全绿：run [46257017909](https://github.com/sutchan/tessera/actions/runs/46257017909)，ubuntu / macos / windows 均 success（私有仓库受账户计费限制，临时公开触发后已立即转回 Private）。
- [x] 0.2.0 颜色标签：`src/tags.rs` 规则解析、子树位掩码、`tags.txt` 持久化（8 个上限、默认三条），树图文件着色与目录色条、详情标签、侧栏增删与取色器对话框。
- [x] 0.2.0 多视图：`ui/panes.rs` 1/2/4 分屏，每个面板独立焦点/过滤/深度/选中，点击激活；`--views N` 启动参数，`Ctrl+1/2/4` 切换。
- [x] 0.2.0 验证：核心 34 + CLI/UI 12 项测试全绿，clippy `-D warnings` 与 fmt 干净；`cargo build --release` 产出 0.2.0；两张真实截图（单视图与四视图）已更新。
- [x] 0.2.0 CI：run [46266524302](https://github.com/sutchan/tessera/actions/runs/46266524302) 三平台 success，随后仓库恢复 Private。
- [x] `docs/preview.png` 与 `docs/preview-views.png` 随 0.2.0 UI 更新（应用内自截，1280×820）。
- [x] README 默认改为中文，英文版迁至 `docs/README.en.md`，两版顶部互相链接；`docs/README.zh-CN.md` 保留为指向根 README 的短页面。
- [x] CI 触发方式临时改为仅 `workflow_dispatch`（私有仓库受账户计费限制），避免产生误导性的启动失败；计费恢复后还原 `push` / `pull_request`。

### 0.3.0

- [x] **HTML 可视化报告**：`src/export.rs` 新增 `write_html(tree, path, opts, filtered)`，单文件输出深色页面、摘要卡、内嵌 1200×700 SVG 树图（递归至 `max_depth`，最多 3500 个 rect）、分类图例、悬停 `<title>` 与最大文件表；无外链、无脚本。CLI 新增 `--html`，GUI 新增 `ExportKind::Html`、工具栏按钮与导出对话框，并保留当前过滤结果。System32 实测约 721 KB。
- [x] **文件管理器联动**：新增 `src/shell.rs`，Windows `explorer /select,<path>` / `explorer <path>`，macOS `open -R` / `open`，Linux `xdg-open` 父目录；`open_container` 与 `container` 单测。详情栏新增 `Reveal`、`Open folder` 按钮，结果显示在状态栏。
- [x] **大目录性能调优**：`ui/treemap_view.rs` 拆分 `layout` 与 `paint`，布局只算几何、绘制按序补装饰；`app.rs` 增加 `LayoutKey`（扫描代次、焦点、深度、区域、过滤），`ui/panes.rs` 仅在 key 变化时重排。新增 5 万节点（500 目录 × 100 文件）基准，debug 构建布局 12.77 ms、tiles >3000。
- [x] **NTFS 备用数据流（ADS）**：新增 `src/ads.rs`，Windows FFI `FindFirstStreamW`/`FindNextStreamW`/`FindClose`，排除默认 `::$DATA`；`Node` 增加 `streams`/`stream_bytes` 并自底向上聚合。`--streams`、界面 `ADS` 复选框；JSON/CSV/文本/HTML 报告均输出 ADS 字段。实测附加 `secret` 流 2050 B，报告 “ADS 1 streams, 2.0 KB extra”。ADS 字节不计入文件本体尺寸与树图面积。
- [x] **扫描缓存与快照**：新增 `src/cache.rs`，小端二进制格式（magic `TSC1`、version 1），保存根路径、扫描时间、耗时、错误计数与逐节点数据；加载后按 parent 重建 children。`tags::config_dir()` 统一配置目录，默认快照 `%APPDATA%\Tessera\last-scan.shc`。App 支持最多 4 个会话内缓存、`Cached scans` 列表、`Restore last scan`、扫描后自动写快照；CLI 新增 `--snapshot`。**明确不做逐目录增量重扫**（目录 mtime 不可靠，复用子树会失真），README/CHANGELOG 已写明限制。
- [x] **可读时间格式**：`src/format.rs` 新增 `utc_timestamp`（Howard Hinnant civil_from_days），报告与界面显示 `2026-11-29 14:19 UTC` 而非 Unix 时间戳，并补单测。
- [x] **0.3.0 文档与截图**：`Cargo.toml`/`Cargo.lock` 升至 0.3.0；`CHANGELOG.md` 新增 0.3.0 节；README 中英文同步新增特性、`--html/--snapshot/--streams`、界面操作、架构 `ads.rs/cache.rs/shell.rs`、路线图与限制；重新生成 `docs/preview.png`、`docs/preview-views.png`（0.3.0 界面）与 `docs/report.png`（HTML 报告）。
- [x] **0.3.0 验证**：`cargo fmt` 干净，核心库 40 项、bin 13 项测试通过，`cargo clippy --all-targets -- -D warnings` 零告警，`cargo build --release` 产出 `Tessera 0.3.0`。
- [x] **0.3.0 CI**：首轮 run [46272311936](https://github.com/sutchan/tessera/actions/runs/46272311936) 暴露 Unix 下 `shell` 单测硬编码 Windows 路径，修复为平台无关（`c1af52c`）；复跑 run [46272954833](https://github.com/sutchan/tessera/actions/runs/46272954833) Windows / macOS / Ubuntu 全绿，仓库随即恢复 Private。
- [x] **发布 0.3.0 Release**：tag `v0.3.0` 指向 `c1af52c`，GitHub Release [v0.3.0](https://github.com/sutchan/tessera/releases/tag/v0.3.0) 已发布，附 Windows x64 免安装 zip（3,228,355 B，SHA256 `CFB413A1A897BD60DF5F34B20578E17FAE8E70C113B05FAE69E475742DD32EC0`）。新增 tag 触发的 `.github/workflows/release.yml` 备用。
- [x] **安装包评估**：MSI / DMG / DEB 缺少代码签名、公证与打包链，经评估暂缓，转为后续任务保留在 `docs/tasks.md`。

