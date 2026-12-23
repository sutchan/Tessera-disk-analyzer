# 剩余外部动作交接清单

> 适用范围：`docs/tasks.md` 当前两项阻塞任务（安装包签名/公证 P2、仓库 SEO/GEO 收口 P3）的解除步骤。
> 最后更新：2026-12-15 16:58（Asia/Shanghai）。

三项阻塞均为管理员一次性 Web UI 操作或外部凭据，GitHub 无对应 REST / GraphQL 写入接口，
不能由 CI 或脚本代办。本清单给出可复用工具；完成任一动作后运行
`scripts/check_external_gates.py` 核验，再把结果交给助手收口归档。

## 通用核验工具

```bash
# 人类可读报告（本机已配置 git credential manager 时无需 token）
py -3 scripts/check_external_gates.py

# 结构化结果，便于交给助手复核
py -3 scripts/check_external_gates.py --json
```

退出码：`0` = 三项全就绪；`1` = 仍有阻塞。脚本只读，不打印 token。
读 Secrets 需带 `repo` 权限的 token（环境变量 `GITHUB_TOKEN` 或 git credential）；
无 token 时该项报 BLOCK，不影响另两项检查。

## 1. GitHub Wiki 首帖（解除 SEO/GEO 收口的一半）

**一次性人工步骤**：

1. 以仓库管理员账号打开 `https://github.com/sutchan/Tessera-disk-analyzer/wiki`。
2. 点击 “Create the first page”，标题填 `Home`，内容可粘贴 `docs/wiki/Home.md` 或先留占位文本，保存。
3. 首帖保存后 GitHub 才生成 `REPO.wiki.git`；此前 API / PAT Basic Auth / 直推均返回 404。

**可复用同步脚本**（首帖完成后执行）：

```bash
py -3 scripts/sync_wiki.py --dry-run   # 预览将同步的 8 个页面文件
py -3 scripts/sync_wiki.py             # 克隆 Wiki → 复制 docs/wiki/*.md → commit → push
```

脚本从 `docs/wiki/` 同步 `Home` / `Installation` / `Usage` / `FAQ` / `Architecture` /
`Comparison` / `_Sidebar` / `_Footer` 共 8 页，忽略 `README.md` 说明文件；在系统临时目录
操作，结束后自动清理，不改主仓库。页面细节与维护规则见 [wiki/README.md](wiki/README.md)，
规范见 [repository-seo.md](repository-seo.md) §5。

**验证**：`check_external_gates.py` 的 `wiki_first_page` 变为 OK；Wiki 标签页显示 ≥5 页、
`_Sidebar` 导航可用。

## 2. 社交预览图上传（解除 SEO/GEO 收口的另一半）

**一次性人工步骤**：

1. 打开仓库 Settings → General → Social preview → Upload an image。
2. 选择 `docs/social-preview.png`（1280×640，标注 `0.4.4`，与已发布的 v0.4.4 一致，231,435 B）。注：`VERSION` 当前为 `0.4.5`（已发布），预览图标注仍是 `0.4.4`；若要求图与 `VERSION` 一致，需先按 `docs/brand.md` 重新生成该图；上传现有图不影响 `social_preview` 门禁判定。
3. 保存后等待 CDN 刷新（通常数分钟）。

GitHub 无上传 API；仓库内新图已就绪，无需重新生成。细节见
[repository-seo.md](repository-seo.md) §13。

**验证**：`check_external_gates.py` 的 `social_preview` 变为 OK（`og:image` 不再指向
`repository-images.githubusercontent.com`）；也可在仓库页查看链接展开预览。

## 3. 安装包签名与公证（解除 P2）

**前置**：需付费的 Windows 代码签名证书（OV/EV，含 `.pfx` 与密码）与 Apple Developer
Program 账号（含 P12 证书、Team ID、应用专用密码）。两者无法由公开 API 代签。

**一次性人工步骤**：在仓库 Settings → Secrets and variables → Actions → New repository
secret 中逐个注入 7 项：

| Secret | 用途 |
|---|---|
| `WINDOWS_CERTIFICATE_B64` | Windows 证书 PFX 的 Base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | PFX 密码 |
| `APPLE_CERT_P12_BASE64` | Apple 证书 P12 的 Base64 |
| `APPLE_CERT_PASSWORD` | P12 密码 |
| `APPLE_ID` | Apple 账号 |
| `APPLE_TEAM_ID` | 开发团队 ID |
| `APPLE_APP_SPECIFIC_PASSWORD` | 应用专用密码 |

**验证**：`check_external_gates.py` 的 `signing_secrets` 变为 OK。随后由助手触发
release workflow（`workflow_dispatch`，无需打 tag），下载签名产物做安装冒烟：
MSI 用 `signtool verify`，DMG 用 `spctl -a` 与 `xcrun stapler validate`，DEB 校验
`dpkg-deb --info`。凭据注入、构建与校验细节见 [installer.md](installer.md) §5/§6。
DEB 无仓库级签名要求。

## 收口动作

三项核验全 OK 后，由助手执行：把 `docs/tasks.md` 对应条目迁移到 `docs/tasks-done.md`
（保留标题、描述、优先级、完成时间与验证证据），更新两份文档时间戳，登记 CHANGELOG，
并按 [versioning.md](versioning.md) 判断是否在发布窗口提升版本。

在此之前，两项任务维持未完成状态，见 [tasks.md](tasks.md)。
