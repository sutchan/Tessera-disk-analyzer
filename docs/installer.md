# 安装包与发布流程

> 适用范围：MSI / DEB / DMG 的构建、校验、签名与公证。
> 版本号唯一来源是根目录 `VERSION`，脚本一律从该文件读取，不得在脚本中硬编码。
> 最后更新：2026-12-14。

## 1. 产物矩阵

| 平台 | 产物 | 命名 | 构建脚本 | 工具链 |
| --- | --- | --- | --- | --- |
| Windows x64 | MSI | `tessera-<版本>-windows-x64.msi` | `scripts/build_msi.py` | WiX v3.14（candle / light） |
| Linux x64 | DEB | `tessera-<版本>-linux-x64.deb` | `scripts/build_deb.py` | 纯 Python，无外部依赖 |
| macOS arm64 | DMG | `tessera-<版本>-macos-arm64.dmg` | `scripts/build_dmg.sh` | macOS 自带 `hdiutil` / `iconutil` / `sips` |

安装包与既有的免安装归档（`tessera-<版本>-<平台>.zip` / `.tar.gz`）并存：前者面向
桌面用户的一键安装，后者面向脚本与 CI 直取。

## 2. 目录与文件

```
packaging/wix/main.wxs      MSI 定义（组件 GUID 与 UpgradeCode 必须长期稳定）
scripts/build_msi.py        MSI 构建 + 可选签名
scripts/build_deb.py        DEB 构建（ar 归档 + control/data tar）
scripts/build_dmg.sh        DMG 构建 + 可选签名与公证
```

## 3. 本地构建

### Windows（MSI）

需要 WiX v3 工具集。可直接下载便携版，无需安装：

```bash
curl -sL -o wix314-binaries.zip \
  https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip
```

解压后把 `candle.exe` / `light.exe` 所在目录交给 `WIX_BIN`，再执行：

```bash
cargo build --release --bin tessera --bin tessera-cli
WIX_BIN=/path/to/wix python scripts/build_msi.py \
  --bin-dir target/release --version 0.4.4 \
  --out dist/tessera-0.4.4-windows-x64.msi
```

未设置 `WIX_BIN` 时，脚本依次查找 `PATH` 与常见安装目录
（`C:\Program Files (x86)\WiX Toolset v3.14\bin` 等）。

### Linux（DEB）

```bash
cargo build --release --bin tessera --bin tessera-cli
python3 scripts/build_deb.py \
  --bin-dir target/release --version 0.4.4 --arch x86_64 \
  --out dist/tessera-0.4.4-linux-x64.deb
```

DEB 结构：ar 归档内含 `debian-binary`、`control.tar.gz`、`data.tar.gz`。
文件树为 `/usr/bin/tessera`、`/usr/bin/tessera-cli`、
`/usr/share/applications/tessera.desktop`、`/usr/share/icons/hicolor/*`、
`/usr/share/doc/tessera/copyright`。

### macOS（DMG）

```bash
cargo build --release --bin tessera --bin tessera-cli
bash scripts/build_dmg.sh \
  --bin-dir target/release --version 0.4.4 \
  --out dist/tessera-0.4.4-macos-arm64.dmg
```

脚本组装 `Tessera.app`（`Info.plist` + `Contents/MacOS` + 图标），用 `iconutil`
把 `assets/brand/tessera-icon-*.png` 合成 `tessera.icns`，再用 `hdiutil` 生成
压缩 DMG，并附 `/Applications` 符号链接。

## 4. CI 集成

`.github/workflows/release.yml` 新增 `installer` 矩阵作业，与 `dist` 并行：

- `windows-latest`：下载与本地一致的 WiX v3.14 便携版 → `scripts/build_msi.py`
- `ubuntu-latest`：`scripts/build_deb.py` → `dpkg-deb --info` / `--contents` 校验
- `macos-latest`：`scripts/build_dmg.sh`

`publish` 作业通过 `pattern: tessera-*` 一并收集安装包产物，随 Release 发布。
安装包作业失败不会阻断已就绪的免安装包发布（`publish` 以 `needs.dist.result` 判定）。

`.github/workflows/ci.yml` 的 `check` 矩阵在 release 构建后顺带构建 MSI 与 DEB，
保证打包脚本的回归能在每次 PR 被发现，代价是复用已有的 release 产物、不重复编译。

`release.yml` 额外支持 `workflow_dispatch`，用于在不打 tag 的情况下验证打包流水线；
手动触发时 `guard` 跳过 tag 校验且 `publish` 不会创建 Release。

## 5. 签名与公证

签名能力全部以 GitHub Secrets 注入；未配置凭据时产出未签名产物，并在构建日志中
明确说明，不做任何隐式降级伪装。

| 平台 | Secrets | 行为 |
| --- | --- | --- |
| Windows | `WINDOWS_CERTIFICATE_B64`、`WINDOWS_CERTIFICATE_PASSWORD` | `signtool sign` + RFC 3161 时间戳；缺失则跳过签名 |
| macOS | `APPLE_CERT_P12_BASE64`、`APPLE_CERT_PASSWORD` | `codesign --options runtime` 签名应用包；缺失则跳过 |
| macOS 公证 | `APPLE_ID`、`APPLE_TEAM_ID`、`APPLE_APP_SPECIFIC_PASSWORD` | `notarytool store-credentials` 注册 `tessera-notary` 配置后公证并装订；缺失则跳过 |
| Linux | — | DEB 不做仓库级签名，由分发方按需用 gpg 签名 |

凭据一律只经环境变量进入构建进程，不写入仓库、日志或产物。

## 6. 校验方式

- MSI：`msiexec /a <msi 绝对路径> /qn /norestart /L*v <log> TARGETDIR=<dir>`
  静默行政解包，在 `TARGETDIR\Tessera\`（WXS 的 `INSTALLFOLDER` 名为
  `Tessera`）下比对 `tessera.exe`、`tessera-cli.exe`、`LICENSE` 是否完整落地，
  并逐一与构建产物做 SHA256 比对。CI 的 Windows `check` 作业在构建后自动
  执行这一步（与 Linux 的 DEB 校验对称）。**不要用 `/qb`**：托管 Runner 无
  交互桌面，基础 UI 或错误对话框会挂起直到 45 分钟作业超时；该步骤另设
  10 分钟 `timeout-minutes` 并落安装日志，失败时打印日志尾部便于定位。
- DEB：`dpkg-deb --info` 读取元数据，`dpkg-deb --contents` 校验文件树与权限。
- DMG：`hdiutil attach` 挂载后检查 `Tessera.app` 结构；CI 中由构建步骤自检产物大小。

## 7. 已知限制

- 未配置签名凭据时，MSI 会触发 Windows SmartScreen 提示，DMG 会被 Gatekeeper
  提示「无法验证开发者」，DEB 无来源校验。这属于预期状态，不是构建缺陷。
- DMG 只在 macOS 上构建；Windows 与 Linux 无法本地复现该产物。
- DEB 的 `Maintainer` 已使用真实维护者地址 `Sut <xepinchan@qq.com>`。
- 升级覆盖依赖 `packaging/wix/main.wxs` 中的固定 `UpgradeCode` 与组件 GUID，
  修改这两者会导致旧版本无法被识别为可升级。
