# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)，不在两处重复保留。
> 最后更新：2026-12-23 20:19（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P2 — 阻塞：外部凭据 / 人工 Web 操作

- [ ] **安装包（MSI / DMG / DEB）**：**打包链已落地**，剩余仅签名与公证凭据。
  - 状态（2026-12-15 22:36）：维持 P2 阻塞，优先级复核后不变。打包链与产物已完整落地（详见 [tasks-done.md](tasks-done.md) 2026-12-14），仅剩签名 / 公证凭据；本次经代理复核 `py -3 scripts/check_external_gates.py` 实测 `signing_secrets` 仍 BLOCK（缺 7 项 Secrets：WINDOWS_CERTIFICATE_* 2 项、APPLE_* 5 项）。凭据为付费代码签名证书与 Apple 开发者账号，无法代办，不作完成标记。逐步操作见 [handoff.md](handoff.md) §3。
  - 解除阻塞条件：仓库 Secrets 提供 `WINDOWS_CERTIFICATE_B64` / `WINDOWS_CERTIFICATE_PASSWORD`，以及 `APPLE_CERT_P12_BASE64` / `APPLE_CERT_PASSWORD` / `APPLE_ID` / `APPLE_TEAM_ID` / `APPLE_APP_SPECIFIC_PASSWORD` 后重跑 release workflow。逐步操作见 [handoff.md](handoff.md) §3；`py -3 scripts/check_external_gates.py` 可一键核验就绪状态。
  - 退出条件：产出经签名 / 公证的 MSI、DMG、DEB，上传 Release 并完成安装冒烟后，方可标记完成并迁入 [tasks-done.md](tasks-done.md)。

### P3 — 阻塞：管理员 Web UI 一次性操作 / 长期信号

- [ ] **GitHub 仓库 SEO / GEO 收口**：主体优化已完成（仓库改名 `sutchan/tessera-disk-analyzer`、中英文 README、`CITATION.cff`、`llms.txt`、逐页元数据/结构化数据、审计脚本与 CI、v0.4.4 Release 正文、品牌查询进入 GitHub top 6；详见 [tasks-done.md 2026-12-08 / 2026-12-10](tasks-done.md)）。
  - 状态（2026-12-15 22:36）：维持 **P3** 阻塞，优先级复核后不变（详见 [tasks-done.md](tasks-done.md)「剩余任务优先级重估」）。产品功能与发布物已完整，剩余为管理员 Web UI 一次性操作（Wiki 首帖、社交预览上传）与长期外部信号，不影响构建/发布/使用；六项取证确认无自动化接口（含系统 Chrome profile 会话失效），审计 25/27 通过。本次经代理复核门禁实测 `wiki_first_page`（`<repo>.wiki.git` 仍 404）、`social_preview`（`og:image` 仍指向 repository-images 旧图）均 BLOCK。两项均为管理员 Web UI 动作，无法代办，不作完成标记。逐步操作见 [handoff.md](handoff.md) §1/§2。
  - 解除阻塞条件：管理员在 Web UI 创建 Wiki 首帖并同步现有 `docs/wiki/`（脚本见 [repository-seo.md](repository-seo.md) §5），再在 Settings → Social preview 上传 `docs/social-preview.png`；复核 `og:image` 已切换后迁移至 [tasks-done.md](tasks-done.md)。`search.generic` 属长期信号（反向链接、star、引用），按季度复测，不作为一次性收口门禁。逐步操作与一键同步脚本见 [handoff.md](handoff.md) §1/§2。

## 已完成

全部已完成条目与发布记录已按 SSOT 规则完整迁入 [tasks-done.md](tasks-done.md)（含 2026-12-23 全量审查修复、语义化 ID、17 文件源码拆分与 0.4.5 版本、2026-12-20 审查修复与 Arc 快照、2026-12-15 22:36 任务板复核与迁移核对、代码健壮性加固与源码拆分、sysinfo / serde_json 补丁升级、2026-12-14 三平台安装包流水线、eframe 0.38 升级适配与 P3 六项遗留收口、2026-12-12 代码审查、2026-12-10 展示站 SEO / GEO、2026-12-08 审查修复与 0.4.4 发布、2026-12-06 版本管理、2026-12-02 品牌资产与应用图标等归档摘要），本清单不再重复保留。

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
- 快照非根节点名必须是单一路径分量且不含 NUL（防路径逃逸）；Unix 上名称含 `\` 的合法文件无法写入并载入快照，需改用重新扫描。
- GUI 的 HTML 导出应用当前完整过滤，JSON 只继承过滤的大小下限，CSV 导出完整树；三份报告口径不同。
- CLI 帮助/终端报告固定英文，HTML 报告固定中文；Ctrl-C 现在优雅取消并落盘部分报告，BrokenPipe 已容忍。
- CJK 字体依赖系统字体，缺少时中文可能显示方框；GUI 无障碍与 UI 自动化验收尚未完成。
- 100 万节点合成树冷扫描已压测（2026-12-23，本机 Windows x64）：1,000,000 文件 / 1,001 目录，CLI 扫描 3.44s、扫描 + JSON/CSV/HTML 三导出 31.59s，`permission_errors=0`、`cancelled=false`；详见 [tasks-done.md](tasks-done.md) 与 `docs/a11y-acceptance.md`。慢盘与四视图过滤仍未压测；公开性能基线仍为 40 万文件 / 146 秒 / 162 MB，该单次合成树数据不替代通用 benchmark。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（详见 [tasks-done.md](tasks-done.md)）。
