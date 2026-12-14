# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)，不在两处重复保留。
> 最后更新：2026-12-14 22:35（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P2 — 阻塞：外部凭据 / 工具链

- [ ] **GitHub 仓库 SEO / GEO 收口**：主体优化已完成（仓库改名 `sutchan/tessera-disk-analyzer`、中英文 README、`CITATION.cff`、`llms.txt`、逐页元数据/结构化数据、审计脚本与 CI、v0.4.3 Release 正文、品牌查询进入 GitHub top 6；详见 [tasks-done.md 2026-12-08 / 2026-12-10](tasks-done.md)）。
  - 复核（2026-12-14 21:45）：维持 P2 阻塞。`docs/wiki/` 9 个源文件已在远端 `main`（raw 均 200），无须重复推送；远端社交预览仍为旧图。新增实证：Wiki 仓库大小写两种 URL 均 404，GraphQL 270 个 mutation 无 wiki/social 字段，Web Basic Auth 无法取得会话与 CSRF，以 `docs/wiki/` 首次 push 初始化仍失败；两项只能由管理员登录 GitHub Web UI 处理。
  - 复核（2026-12-14 22:03）：维持 P2。审计实测 25/27 通过，失败项为 `wiki.pages`（0 / 需 ≥5）与 `search.generic`（0 / 需 ≥1）；`CITATION.cff` 已用 PyYAML 解析通过。补充实证：`PATCH has_wiki` 关开后 `repo.wiki.git` 仍 404（开关不会重建仓库）；带凭据直推返回 `remote: Repository not found`。当前 `og:image` 指向 `repository-images.githubusercontent.com` 上**已上传的旧版自定义图**（v0.4.1 设计、含旧 slug `sutchan/Tessera`），而仓库内 `docs/social-preview.png` 是新版设计但仍标注 0.4.3——上传前需确认图内版本标注与 `VERSION` 一致。
  - 剩余项：① GitHub Wiki 首帖——实测 Wiki 未初始化（`repo.wiki.git` 返回 404），GitHub 要求先在 Web UI 创建 `Home` 首帖后该仓库才存在，API 与直接 push 均无法创建；首帖创建后再用现有 `docs/wiki/` 源同步。② GitHub 社交预览图仍为旧图，需在仓库 Settings 手动上传，REST API 无对应端点。
  - 解除阻塞条件：管理员在 Web UI 创建 Wiki 首帖并同步现有 `docs/wiki/`（脚本见 `docs/repository-seo.md` §落地步骤），再在 Settings 上传新预览图；完成后迁移至 [tasks-done.md](tasks-done.md)。

- [ ] **安装包（MSI / DMG / DEB）**：**打包链已落地**，剩余仅签名与公证凭据。
  - 复核（2026-12-14 21:45）：维持 P2 暂缓；本环境仍无 `signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker，也无代码签名证书与 Apple 公证凭据，无法构建、签名、公证与验收，不作完成标记。
  - 进展（2026-12-14 22:03）：本机缺 WiX 与 macOS 工具链，但 **CI 即三平台打包链**，故改为落地打包流水线：新增 `packaging/wix/main.wxs`（WiX v3 定义，固定 UpgradeCode 与组件 GUID、开始菜单快捷方式）、`scripts/build_msi.py`（可选 `signtool` 签名）、`scripts/build_deb.py`（纯 Python ar 打包，本地与 CI 产出一致）、`scripts/build_dmg.sh`（app bundle + `iconutil` + `hdiutil`，可选 `codesign` 与 `notarytool` 公证）。`release.yml` 新增 `installer` 矩阵作业并把 MSI/DEB/DMG 随 Release 一起发布，安装包失败不阻断免安装包发布；`ci.yml` 在既有 release 构建后顺带重建 MSI 与 DEB 做回归校验。规范见 `docs/installer.md`。
  - 本地验证（2026-12-14 22:03）：MSI 以 WiX v3.14 构建成功（3,362,816 B，零告警），`msiexec /a` 行政解包退出码 0，`tessera.exe` / `tessera-cli.exe` / `LICENSE` 三件套齐全，两个二进制哈希与构建产物逐字节一致；DEB ar 结构为 `debian-binary` / `control.tar.gz` / `data.tar.gz`，control 字段完整，文件树权限正确（`/usr/bin/*` 0755、资源 0644）；`cargo fmt` / `clippy -D warnings` / 103 项测试全通过。
  - CI 验证（2026-12-14 22:32）：CI run `49308026370` 与 Release 手动触发 run `49308058680` 均 **success**；`installer` 矩阵三个平台全绿——Windows 的 `Build MSI` + `Checksums`、Linux 的 `Build DEB` + `Verify DEB`（`dpkg-deb --info` / `--contents`）、macOS 的 `Build DMG` 均成功。产物实测：macOS DMG 3,461,798 B，`koly` 签名有效、SHA256 与 `.sha256` 文件逐字节一致；Linux DEB 的 ar 三成员与 `md5sums` 覆盖全部 10 个数据文件且摘要逐条校验一致。
  - 剩余项：① Windows 代码签名（`signtool` + RFC 3161 时间戳）；② macOS `codesign` 与 `notarytool` 公证装订；③ DEB 维护者邮箱占位需替换为真实地址。三项均依赖外部凭据，脚本与 CI 已就位，凭据到位即启用。
  - 解除阻塞条件：仓库 Secrets 提供 `WINDOWS_CERTIFICATE_B64` / `WINDOWS_CERTIFICATE_PASSWORD`，以及 `APPLE_CERT_P12_BASE64` / `APPLE_CERT_PASSWORD` / `APPLE_ID` / `APPLE_TEAM_ID` / `APPLE_APP_SPECIFIC_PASSWORD`。
  - 退出条件：产出经签名 / 公证的 MSI、DMG、DEB，上传 Release 并完成安装冒烟后，方可标记完成并迁入 [tasks-done.md](tasks-done.md)。

### P3 — 可自行推进

- [ ] **eframe 0.38 升级适配**：Dependabot PR #5 把 `eframe` 从 0.37 提到 0.38，但 egui 0.38 有破坏性 API 变更——`ColorImage::size` 由字段变为方法、`pixels` 字段改为私有，导致 `src/app/help.rs:118` 的 `save_png` 编译失败（`E0615` / `E0616`），CI 在三个平台的 Lints 步骤均红。需改用新的像素访问接口（如 `as_raw`），并按 `docs/versioning.md` 判断是否随之切版本。优先级：P3（依赖升级阻塞，非功能缺陷）。

## 已完成

全部已完成条目与发布记录已按 SSOT 规则完整迁入 [tasks-done.md](tasks-done.md)（含 2026-12-14 三平台安装包流水线与 P3 六项遗留收口、2026-12-12 代码审查、2026-12-10 展示站 SEO / GEO、2026-12-08 审查修复与 0.4.4 发布、2026-12-06 版本管理、2026-12-02 品牌资产与应用图标等归档摘要），本清单不再重复保留。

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
