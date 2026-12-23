# Tessera 项目记忆

> 面向后续接手者的当前状态快照。最后更新：2026-12-23，对应 `0.4.5`（已发布：全量审查修复 + 语义化 ID + 17 文件源码拆分 + reduced-motion + CI 门禁修复 + 版本契约修正）。
> 规范以[项目规范](project-standard.md)为准，结构以[技术架构](architecture.md)为准，任务以[任务清单](tasks.md)为准；本文件只记录跨会话需要快速恢复的上下文。

## 身份与入口

- 产品：Tessera，单机、只读、跨平台的磁盘空间分析器（Rust + egui/eframe，GUI 与 CLI 双入口）。
- 仓库：`https://github.com/sutchan/tessera-disk-analyzer`；分支 `main`；展示页 `https://tessera.appti.cn/`。
- 本地检出：`E:\Github\Tessera`；主 crate 为 `tessera`，控制台入口为 `tessera-cli`。
- 许可证：MIT；MSRV：Rust 1.95；Edition 2021。

## 当前版本与发布

- 唯一版本源：仓库根 `VERSION`，当前 `0.4.5`（2026-12-23 bump patch，13 个派生面已同步）。`v0.4.5` tag 已推送，Release workflow run `51326479244` 8/8 全绿并于 12:07 UTC 发布 [v0.4.5](https://github.com/sutchan/Tessera-disk-analyzer/releases/tag/v0.4.5)，12 个资产（三平台 zip/tar.gz + MSI/DMG/DEB + 各自 sha256）；README 与展示页下载入口指向该 tag。
- 派生面共 13 处，由 `scripts/version.py` 管理：`Cargo.toml`、`Cargo.lock`、中英文 README、展示页徽标/中英文版本说明/Release 按钮、`site/README.md`、项目规范、架构、功能规格。
- 历史面（CHANGELOG 旧段落、tasks-done、可行性快照、旧 tag/Release、第三方依赖版本）不参与同步。
- 发布顺序：功能提交 → CI 全绿 → `VERSION` 提升与派生 → 版本提交 → CI 全绿 → `vX.Y.Z` tag → Release workflow。禁止先发 tag 再改版本。
- 发布门槛实测（2026-12-23）：CI run `51311256502`（`6ef39ca`）为 `completed / cancelled`——6 个 job 中 5 个 success，Windows `check` 卡在 `Verify MSI installer` 直到 45 分钟作业超时；run 62–67 均为同症状，故 §4.2-6「三平台全绿」从未满足。双重根因：`msiexec /a ... /qb` 基础 UI 在托管 Runner 无交互桌面弹对话框挂起且 MSI 用相对路径；被挂起掩盖的文件检查还写错目录（应在 `TARGETDIR\Tessera\`，WXS `INSTALLFOLDER` 名为 `Tessera`）。已改为绝对路径 + `/qn /norestart` + `/L*v` 日志 + 步骤级 10 分钟超时 + 子目录三文件 SHA256 比对（见 `docs/installer.md` §6）；本机用同版 WiX v3.14 复现确认。**打 `v0.4.5` tag 前必须确认修复 push 后的新 run 全绿并保存链接**。
- 2026-12-12 代码审查修复为进入 `0.4.4` 之后的待发布变更：去除聚合/预览子列表克隆、饱和算术与边界加固、快照根路径长度扣减、标签位掩码越界防护、祖先遍历防环、Esc 层级关闭弹窗、过滤全空提示、导出失败文案收敛；`VERSION` 仍保持 `0.4.4`，尚未打 tag 或发 Release。本地 91 项测试、严格 Clippy 与格式门禁通过；三平台结论以 CI 为准。
- 2026-12-23 全量审查修复与拆分仍属 `0.4.5` 的待发布内容：修复 `parse_size` 溢出、CLI 选项值吞并、快照节点名路径逃逸与写入上限不一致、预览 `cancelled` 伪装、live 目录计数、GUI 快捷键在输入框聚焦时误触发、同 root 预览的 `tree_version` 失效、树图文字锚点 / 工具栏阈值 / 四视图裁剪等 17 项；17 个超 200 行文件全部拆为子模块（158 个 `.rs`，最大 200 行）；egui 控件 ID 改为 kebab-case 语义名。新增 80 项回归测试，全量 204 项通过（lib 73 / GUI 119 / CLI 12），严格 Clippy 0 警告、fmt 与无 GUI 构建通过，CLI 真实扫描 + JSON/CSV/HTML 导出冒烟通过。
- 版本契约修正：`scripts/versioning/surfaces.py` 的「project-standard current release status」现在接受「已发布 / 待发布」两种措辞，脚本只校验版本号一致，不再把未发布版本写成已发布；`docs/versioning.md` 已同步。
- 新增 reduced-motion 支持（`src/ui/motion.rs`，WCAG 2.3.3）：跟随系统偏好（Windows `SPI_GETCLIENTAREAANIMATION` / macOS `reduceMotion` / Unix 环境变量与 GNOME `enable-animations`），`TESSERA_REDUCE_MOTION=1|0` 可覆盖；开启后关闭 egui 动画、扫描浮层用静态指示点与静止进度条。功能规格 NFR-06、README、CHANGELOG 已同步。
- 本轮遗留项（CLI Ctrl-C 取消、原子写回滚、JSON 深度兜底、TagSet 封装、预览缓存抖动/快照写阻塞、命名与魔法数字）此前已收口或登记在 `docs/tasks.md` P3，附退出条件；不要在未评估前并入发布版本。
- 2026-12-15 健壮性加固仍属 `0.4.4` 之后的待发布变更，`VERSION` 保持 `0.4.4`（不 bump，下载入口仍指向已发布的真实 v0.4.4 产物与其 SHA256）：`finalize`/`filtered_sizes`/`TagSet::hits` 加环访问守卫、GUI 与 CLI 改用 `args_os()` 容忍非 UTF-8 路径、快照写入不再在持树借用时 join 旧 writer；展示页纠正 egui 0.37 / Ctrl-C / 压缩稀疏去重 / 下载平台文案与 13 ms 基准口径；Python 审计脚本拆为 `scripts/seo/`、`scripts/versioning/`，`tree.rs` 查询方法拆到 `tree/lookup.rs`。本地 104 项测试（67+27+10）、严格 Clippy、`fmt --check`、无 GUI 构建、`version.py check`、展示页 SEO 严格审计 0/0 全绿；三平台结论以 CI 为准。

## 工程约束

- 所有 Rust 源文件 ≤200 行；超出必须拆模块，不靠压缩空行规避。
- 核心库不得依赖 egui/eframe；生产代码不得无守卫 `unwrap()`；`unsafe` 仅限 `src/ads.rs` 的 Windows ADS FFI。
- 符号链接永不跟随；文件管理器调用使用参数数组，不拼 shell 字符串。
- 导出必须保持 HTML/JSON 转义、CSV 防公式注入；快照读取有节点数、名称长度与结构校验。
- CI 覆盖 Ubuntu / macOS / Windows、MSRV 1.95、严格 Clippy、全量测试、无 GUI 构建与版本一致性；本机不替代三平台 CI。

## 常用命令

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo check --no-default-features --all-targets
python scripts/version.py check
python scripts/version.py sync
```

Windows 本机若默认 PATH 没有 Rust，可使用已安装的 stable MSVC 工具链目录；链接依赖 Visual Studio 的 MSVC `link.exe` 与可用 Windows SDK 导入库。该环境属于本机特例，不写入仓库配置。

**本机完整门禁配方（Git Bash）**：默认 PATH 下 `/usr/bin/link`（GNU coreutils）会抢占 MSVC `link.exe`，报 `link: missing operand after '\377\376'`；把 MSVC 置前后又会报 `LNK1181: 无法打开输入文件 kernel32.lib` / `msvcrt.lib`。三行 export 可解：

```bash
MSVC="/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC/14.44.35207"
export PATH="$MSVC/bin/Hostx64/x64:$PATH"
export LIB="C:\\Users\\Admin\\toolchains\\winsdk-x64\\c\\um\\x64;C:\\Users\\Admin\\toolchains\\winsdk-x64\\c\\ucrt\\x64;C:\\Program Files (x86)\\Microsoft Visual Studio\\2022\\BuildTools\\VC\\Tools\\MSVC\\14.44.35207\\lib\\x64"
```

SDK 导入库来自 NuGet 包 `Microsoft.Windows.SDK.CPP.x64`（`C:\Users\Admin\toolchains\winsdk-x64`），CRT 库在 MSVC `lib/x64`，`cvtres.exe` 在 MSVC `bin/Hostx64/x64`。`cargo build` 后 `tessera-cli --version` 读取 `env!("CARGO_PKG_VERSION")`，冒烟前记得重建，否则会看到旧版本号。

## 近期关键决策

- 展示页双语采用单文件内联实现：`?lang=en|zh` 优先，其次 `localStorage` 的 `tessera-lang`，最后跟随浏览器语言；切换同步 `<html lang>`、标题、描述、Open Graph、图片 alt 与 aria 标签。
- 展示站从 2 份 HTML 扩为 4 份：新增 `/guide/`（排查指南）与 `/cli/`（CLI 参考），共用 `site/assets/pages.css`；两页把中英文同时写入 DOM，用 `html[data-lang]` 切显隐，避免复制首页 93 KB 的 `data-i18n` 字典。
- 站点 SEO 的规范地址只取中文路径（`/`、`/guide/`、`/cli/`），英文由 `?lang=en` 作 hreflang 替代、canonical 不回指英文；这是避免同一文档两份竞争规范的取舍，英文若要独立收录需迁移到 `/en/` 物理目录。
- 站点质量由 `scripts/site_seo_audit.py`（+ `site_seo_checks.py`）静态审计，CI 的 `site seo/geo` 作业以 `--strict` 运行；页面清单写在 `site_seo_checks.PAGES`，新增页面必须同步注册、sitemap 与 `llms.txt`。
- 站点规范集中在 `docs/site-seo-geo.md`（逐页元数据矩阵、标题层级、内链图、关键词地图、预算、校验与前后对比），与仓库级 `docs/repository-seo.md` 分工不重叠。
- 版本管理采用“单一可编辑值 + 自动派生 + CI/Release 双重校验”，不维护第二份版本号。
- 扫描不做逐目录增量重扫：目录 mtime 不能反映已有文件内容变化，使用快照或显式 Rescan。
- 代码审查修复遵循“先保证旧状态可达，再替换新状态”：扫描重启失败不取消旧扫描，UI 对陈旧 `NodeId` 不再直接索引。

## 当前已知限制

- MSI / DMG / DEB 打包链已落地（`docs/installer.md`），但缺付费签名与 Apple 公证凭据，产物均未签名；Windows 另有 x64 免安装 zip 与源码构建。
- 快照可能过期，恢复时状态栏会标注；快照不保存标签与界面状态。
- 扫描预览最多显示 3 层目录 / 4 层文件；侧栏文件类型分布只统计可见节点。
- ADS 字节不计入文件本体大小与树图面积；无法读取命名流时按 0 条处理，不中断扫描。
- `one-file-system` 仅 Unix 生效；Windows 按盘符自然分段。
- 文件大小为逻辑长度，压缩、稀疏、去重文件可能高估；硬链接会重复计入。
- 非 UTF-8 文件名会被跳过并计错；GUI 的 CJK 字体依赖系统字体。
- 100 万节点合成树冷扫描已压测（2026-12-23 本机 Windows x64）：1,000,000 文件 / 1,001 目录，扫描 3.44s、扫描 + 三导出 31.59s（导出开销 28.15s），JSON 90,102,526 B / CSV 93,000,078 B（100 万行）/ HTML 3,568 B，无权限错误；慢盘与四视图过滤仍未压测，当前公开基线仍为 40 万文件 / 146 秒 / 162 MB。
- GitHub Wiki 首帖与社交预览上传仍待网页操作收口。
- 展示站英文没有独立 URL；`/guide/`、`/cli/` 的 H1 纯文本同时包含中英文（DOM 双写），适合人类与检索，不适合逐字引用锚点。

## 维护约定

- 任务只写 `docs/tasks.md`；完成后迁入 `docs/tasks-done.md`，两处不重复。
- 影响用户可见行为的改动更新 `CHANGELOG.md`；架构变化更新 `architecture.md`；行为/验收变化更新 `functional-spec.md`。
- 提交前保持工作树只含预期改动；临时构建目录、日志与本机导入库不得入库。
