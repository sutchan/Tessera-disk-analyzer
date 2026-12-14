# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)，不在两处重复保留。
> 最后更新：2026-12-14 20:43（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P2 — 阻塞：外部凭据 / 工具链

- [ ] **GitHub 仓库 SEO / GEO 收口**：主体优化已完成（仓库改名 `sutchan/tessera-disk-analyzer`、中英文 README、`CITATION.cff`、`llms.txt`、逐页元数据/结构化数据、审计脚本与 CI、v0.4.3 Release 正文、品牌查询进入 GitHub top 6；详见 [tasks-done.md 2026-12-08 / 2026-12-10](tasks-done.md)）。
  - 优先级复核（2026-12-14 20:37）：维持 P2；仅剩两项外部收口，不影响产品功能。
  - 事实复核（2026-12-14 20:43）：`docs/wiki/` 的 9 个源文件已推送至远端 `main`（`raw.githubusercontent.com/.../docs/wiki/*.md` 均返回 200），无需重复推送；远端社交预览图经 og:image 与本地 `docs/social-preview.png` 目视比对确认为旧版。
  - 剩余项：① GitHub Wiki 首帖——实测 Wiki 未初始化（`repo.wiki.git` 返回 404），GitHub 要求先在 Web UI 创建 `Home` 首帖后该仓库才存在，API 与直接 push 均无法创建；首帖创建后再用现有 `docs/wiki/` 源同步。② GitHub 社交预览图仍为旧图，需在仓库 Settings 手动上传，REST API 无对应端点。
  - 解除阻塞条件：管理员在 Web UI 创建 Wiki 首帖并同步现有 `docs/wiki/`（脚本见 `docs/repository-seo.md` §落地步骤），再在 Settings 上传新预览图；完成后迁移至 [tasks-done.md](tasks-done.md)。

- [ ] **安装包（MSI / DMG / DEB）**：依赖 Windows 代码签名证书、macOS 公证与 Linux 打包链，**暂缓**；当前以 Windows x64 免安装 zip + 源码构建承接。
  - 优先级复核（2026-12-14 20:37）：维持 P2；不影响源码与静态展示页交付，仅为发布形态补齐。
  - 状态复核：本环境无 `signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker；无代码签名证书与 Apple 公证凭据。缺少外部资源与工具链，无法构建、签名、公证与验证产物，维持暂缓。
  - 解除阻塞条件：① 提供 Rust 1.95 工具链与三平台打包链；② 提供代码签名证书与 Apple 公证账号；③ 在具备条件的机器/CI 完成构建、签名、公证与验收。
  - 退出条件：产出经签名 / 公证的 MSI、DMG、DEB，上传 Release 并完成安装冒烟后，方可标记完成并迁入 [tasks-done.md](tasks-done.md)。

## 已完成

全部已完成条目与发布记录已按 SSOT 规则完整迁入 [tasks-done.md](tasks-done.md)（含 2026-12-14 P3 六项遗留收口、2026-12-12 代码审查、2026-12-10 展示站 SEO / GEO、2026-12-08 审查修复与 0.4.4 发布、2026-12-06 版本管理、2026-12-02 品牌资产与应用图标等归档摘要），本清单不再重复保留。

## 已知限制

- 仓库已转为 Public，CI 使用 GitHub 托管 Runner（ubuntu / macOS / Windows），`push` 到 `main` 与 Pull Request 自动触发；不再依赖自托管 Runner 或账户 Actions 预算。
- CodeQL 默认设置仅支持 Actions 工作流扫描；Rust 源码不在 CodeQL 支持语言内，依赖漏洞由 Dependabot alerts 与 security updates 覆盖。
- 发布不可变已启用，`v*` 标签受规则集保护；发布前仍需三平台 CI 全绿。
- 版本一致性由 CI 的 `version consistency` 作业与 Release guard 保障；本地只运行轻量校验，不替代三平台构建。
- **不做逐目录增量重扫**：目录 mtime 不随已有文件内容修改而变化，复用子树会导致尺寸失真；使用快照或显式 Rescan 代替。
- 快照可能过期，恢复时状态栏会标注；快照只保存树数据，不保存标签与界面状态。
- 扫描预览最多显示 3 层目录 / 4 层文件，侧栏文件类型分布只统计可见节点，完整扫描结束后才精确。
- ADS 字节不计入文件本体大小，也不参与树图面积。
- ADS 枚举为尽力而为：无法读取命名流的文件按 0 条流处理，不中断扫描；非 NTFS 文件系统通常没有命名流。
- 符号链接永不跟随，只计数（避免环与重复统计）。
- `one-file-system` 仅 Unix 生效；Windows 上按盘符自然分段。
- 权限不足的目录计入 `permission_errors`，不会中断扫描。
- 文件大小是逻辑长度：压缩、稀疏、去重文件可能高估实际占用；硬链接会重复计入。
- 非 UTF-8 文件名会被跳过并计错；根路径/导出路径使用 `to_string_lossy()`。
- GUI 的 HTML 导出应用当前完整过滤，JSON 只继承过滤的大小下限，CSV 导出完整树；三份报告口径不同。
- CLI 帮助/终端报告固定英文，HTML 报告固定中文；Ctrl-C 现在优雅取消并落盘部分报告，BrokenPipe 已容忍。
- CJK 字体依赖系统字体，缺少时中文可能显示方框；GUI 无障碍与 UI 自动化验收尚未完成。
- 100 万节点、慢盘、四视图过滤尚未压测；当前性能基线为 40 万文件 / 146 秒 / 162 MB。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
