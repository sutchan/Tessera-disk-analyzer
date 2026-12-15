# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)，不在两处重复保留。
> 最后更新：2026-12-15 16:58（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P2 — 阻塞：外部凭据 / 人工 Web 操作

- [ ] **安装包（MSI / DMG / DEB）**：**打包链已落地**，剩余仅签名与公证凭据。
  - 状态（2026-12-15 16:44）：维持 P2 阻塞。三平台打包脚本与 CI 已落地并通过验证（CI run `49308026370`、Release run `49308058680` 全绿），MSI / DEB / DMG 产物随 Release 发布；DEB `Maintainer` 已改为真实地址 `Sut <xepinchan@qq.com>`。本次复核实测仓库 Actions Secrets 为 0 个——Windows 签名与 Apple 公证凭据均未提供；公开 API、PAT Basic Auth 与浏览器会话三路尝试均无法代签或用平台凭据绕过，故只能等管理员注入 Secrets。
  - 解除阻塞条件：仓库 Secrets 提供 `WINDOWS_CERTIFICATE_B64` / `WINDOWS_CERTIFICATE_PASSWORD`，以及 `APPLE_CERT_P12_BASE64` / `APPLE_CERT_PASSWORD` / `APPLE_ID` / `APPLE_TEAM_ID` / `APPLE_APP_SPECIFIC_PASSWORD` 后重跑 release workflow。逐步操作见 [handoff.md](handoff.md) §3；`py -3 scripts/check_external_gates.py` 可一键核验就绪状态。
  - 退出条件：产出经签名 / 公证的 MSI、DMG、DEB，上传 Release 并完成安装冒烟后，方可标记完成并迁入 [tasks-done.md](tasks-done.md)。

### P3 — 阻塞：管理员 Web UI 一次性操作 / 长期信号

- [ ] **GitHub 仓库 SEO / GEO 收口**：主体优化已完成（仓库改名 `sutchan/tessera-disk-analyzer`、中英文 README、`CITATION.cff`、`llms.txt`、逐页元数据/结构化数据、审计脚本与 CI、v0.4.4 Release 正文、品牌查询进入 GitHub top 6；详见 [tasks-done.md 2026-12-08 / 2026-12-10](tasks-done.md)）。
  - 状态（2026-12-15 16:44）：优先级 P2 → **P3**。理由：产品功能与对外发布物已完整，剩余均为管理员 Web UI 一次性操作或长期外部信号，不影响构建/发布/使用。本次复核实证：仓库 `has_wiki: true` 但 `REPO.wiki.git` 仍 404；访问 `/wiki` 与 `/wiki/_new`（含 PAT Basic Auth）均被重定向回仓库主页、无表单与 CSRF；IDE 内置浏览器显示 Sign in 未登录；GraphQL mutation introspection 复核无 Wiki / social preview 写入接口；WebSearch 确认截至 2026-12 GitHub 官方仍无对应 REST / GraphQL API。`og:image` 仍指向旧图（仓库内新图已标注 0.4.4、与 `VERSION` 一致）。审计实测 25/27 通过，失败项 `wiki.pages` 0/≥5、`search.generic` 0/≥1。
  - 解除阻塞条件：管理员在 Web UI 创建 Wiki 首帖并同步现有 `docs/wiki/`（脚本见 `docs/repository-seo.md` §5），再在 Settings → Social preview 上传 `docs/social-preview.png`；复核 `og:image` 已切换后迁移至 [tasks-done.md](tasks-done.md)。`search.generic` 属长期信号（反向链接、star、引用），按季度复测，不作为一次性收口门禁。逐步操作与一键同步脚本见 [handoff.md](handoff.md) §1/§2。

## 已完成

全部已完成条目与发布记录已按 SSOT 规则完整迁入 [tasks-done.md](tasks-done.md)（含 2026-12-15 sysinfo / serde_json 补丁升级、2026-12-14 三平台安装包流水线、eframe 0.38 升级适配与 P3 六项遗留收口、2026-12-12 代码审查、2026-12-10 展示站 SEO / GEO、2026-12-08 审查修复与 0.4.4 发布、2026-12-06 版本管理、2026-12-02 品牌资产与应用图标等归档摘要），本清单不再重复保留。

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
