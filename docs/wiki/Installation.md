# 安装 Tessera

Tessera 提供三平台免安装包与源码构建两种方式。预编译包不写系统目录，解压即可运行。

## 预编译包

从 [latest release](https://github.com/sutchan/tessera-disk-analyzer/releases/latest) 下载：

| 平台 | 包名后缀 | 内容 |
| --- | --- | --- |
| Windows 10/11 x64 | `-windows-x64.zip` | `tessera.exe`、`tessera-cli.exe` |
| macOS Apple Silicon (arm64) | `-macos-arm64.tar.gz` | `tessera`、`tessera-cli` |
| Linux x64 | `-linux-x64.tar.gz` | `tessera`、`tessera-cli` |

每个包都附带同名 `.sha256` 文件。下载后先校验：

```bash
# Linux
sha256sum -c tessera-*-linux-x64.tar.gz.sha256

# macOS
shasum -a 256 -c tessera-*-macos-arm64.tar.gz.sha256

# Windows PowerShell
Get-FileHash .\tessera-*-windows-x64.zip -Algorithm SHA256
```

> macOS 未签名包首次打开可能被 Gatekeeper 拦截。可在 Finder 中右键 → 打开，或按发布说明中的方式移除 quarantine 属性后再运行。

## 从源码构建

需要 Rust 1.95 或更新版本。

```bash
git clone https://github.com/sutchan/tessera-disk-analyzer.git
cd tessera-disk-analyzer
cargo build --release
```

产物：

- `target/release/tessera` 或 `tessera.exe`：GUI；
- `target/release/tessera-cli` 或 `tessera-cli.exe`：命令行。

只要核心库与 CLI、不构建 GUI：

```bash
cargo build --release --no-default-features
```

## 平台依赖

| 平台 | 依赖 |
| --- | --- |
| Windows | MSVC 工具链（Visual Studio Build Tools，含 `cvtres`）与 Windows 10/11 SDK 导入库 |
| macOS | Xcode Command Line Tools |
| Linux | `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev` |

## 常见安装错误

| 现象 | 原因 | 处理 |
| --- | --- | --- |
| `cargo` 找不到 | Rust 未安装或不在 PATH | 安装 rustup，重新打开终端 |
| Linux 链接失败，缺少 `xkbcommon` / `wayland` | 未安装窗口库 | 按上表安装开发包 |
| Windows 缺少 `cvtres` 或 SDK 导入库 | MSVC/SDK 组件不全 | 安装 Visual Studio Build Tools 的 C++ 与 Windows SDK |
| macOS 提示“无法验证开发者” | 未签名/未公证 | 右键打开，或按发布说明处理 quarantine |
| 运行 GUI 无窗口 | 使用了 `--no-default-features` 构建 | 重新执行默认特性构建 |

更多构建细节见 [Architecture](Architecture) 与仓库中的 [CONTRIBUTING.md](https://github.com/sutchan/tessera-disk-analyzer/blob/main/.github/CONTRIBUTING.md)。
