# Tessera 项目记忆

> 面向后续接手者的当前状态快照。最后更新：2026-12-15，对应 `0.4.4`（待发布修复：健壮性加固 + 源码拆分 + 展示页内容校正）。
> 规范以[项目规范](project-standard.md)为准，结构以[技术架构](architecture.md)为准，任务以[任务清单](tasks.md)为准；本文件只记录跨会话需要快速恢复的上下文。

## 身份与入口

- 产品：Tessera，单机、只读、跨平台的磁盘空间分析器（Rust + egui/eframe，GUI 与 CLI 双入口）。
- 仓库：`https://github.com/sutchan/tessera-disk-analyzer`；分支 `main`；展示页 `https://tessera.appti.cn/`。
- 本地检出：`E:\Github\Tessera`；主 crate 为 `tessera`，控制台入口为 `tessera-cli`。
- 许可证：MIT；MSRV：Rust 1.95；Edition 2021。

## 当前版本与发布

- 唯一版本源：仓库根 `VERSION`，当前 `0.4.4`。
- 派生面共 13 处，由 `scripts/version.py` 管理：`Cargo.toml`、`Cargo.lock`、中英文 README、展示页徽标/中英文版本说明/Release 按钮、`site/README.md`、项目规范、架构、功能规格。
- 历史面（CHANGELOG 旧段落、tasks-done、可行性快照、旧 tag/Release、第三方依赖版本）不参与同步。
- 发布顺序：功能提交 → CI 全绿 → `VERSION` 提升与派生 → 版本提交 → CI 全绿 → `vX.Y.Z` tag → Release workflow。禁止先发 tag 再改版本。
- 2026-12-12 代码审查修复为进入 `0.4.4` 之后的待发布变更：去除聚合/预览子列表克隆、饱和算术与边界加固、快照根路径长度扣减、标签位掩码越界防护、祖先遍历防环、Esc 层级关闭弹窗、过滤全空提示、导出失败文案收敛；`VERSION` 仍保持 `0.4.4`，尚未打 tag 或发 Release。本地 91 项测试、严格 Clippy 与格式门禁通过；三平台结论以 CI 为准。
- 本轮遗留项（CLI Ctrl-C 取消、原子写回滚、JSON 深度兜底、TagSet 封装、预览缓存抖动/快照写阻塞、命名与魔法数字）已登记在 `docs/tasks.md` P3，附退出条件；不要在未评估前并入发布版本。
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

- 无 MSI / DMG / DEB 安装包；Windows 以 x64 免安装 zip 与源码构建为主。
- 快照可能过期，恢复时状态栏会标注；快照不保存标签与界面状态。
- 扫描预览最多显示 3 层目录 / 4 层文件；侧栏文件类型分布只统计可见节点。
- ADS 字节不计入文件本体大小与树图面积；无法读取命名流时按 0 条处理，不中断扫描。
- `one-file-system` 仅 Unix 生效；Windows 按盘符自然分段。
- 文件大小为逻辑长度，压缩、稀疏、去重文件可能高估；硬链接会重复计入。
- 非 UTF-8 文件名会被跳过并计错；GUI 的 CJK 字体依赖系统字体。
- 100 万节点、慢盘与四视图过滤尚未压测；当前公开基线为 40 万文件 / 146 秒 / 162 MB。
- GitHub Wiki 首帖与社交预览上传仍待网页操作收口。
- 展示站英文没有独立 URL；`/guide/`、`/cli/` 的 H1 纯文本同时包含中英文（DOM 双写），适合人类与检索，不适合逐字引用锚点。

## 维护约定

- 任务只写 `docs/tasks.md`；完成后迁入 `docs/tasks-done.md`，两处不重复。
- 影响用户可见行为的改动更新 `CHANGELOG.md`；架构变化更新 `architecture.md`；行为/验收变化更新 `functional-spec.md`。
- 提交前保持工作树只含预期改动；临时构建目录、日志与本机导入库不得入库。
