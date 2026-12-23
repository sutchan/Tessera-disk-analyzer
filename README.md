<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/tessera-logo-light.png">
    <img src="assets/brand/tessera-logo-dark.png" width="380" alt="Tessera — cross-platform disk space analyzer">
  </picture>
</p>

# Tessera — 跨平台磁盘空间分析器

**看清磁盘空间去了哪里。**<br>
**Tessera is an open-source disk space analyzer and treemap visualizer for Windows, macOS and Linux.** Built with Rust + egui, with both a GUI and a CLI, fully local.

简体中文 | [English](docs/README.en.md)

[![CI](https://github.com/sutchan/tessera-disk-analyzer/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sutchan/tessera-disk-analyzer/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/sutchan/tessera-disk-analyzer?sort=semver)](https://github.com/sutchan/tessera-disk-analyzer/releases)
[![License](https://img.shields.io/github/license/sutchan/tessera-disk-analyzer)](https://github.com/sutchan/tessera-disk-analyzer/blob/main/LICENSE)

**目录**：[项目简介](#项目简介) · [核心功能](#核心功能) · [安装](#安装) · [使用](#使用) · [常见问题](#常见问题) · [项目事实](#项目事实) · [文档与链接](#文档与链接) · [贡献与许可证](#贡献行为准则与许可证)

## 项目简介

Tessera 是一款开源、跨平台、完全本地运行的**磁盘空间分析器（disk space analyzer）**与**树图可视化工具（treemap visualizer）**。它把文件和文件夹铺成面积与真实字节成正比的矩形，让你一眼看出大文件、缓存目录和空间黑洞在哪里。

它适合这些场景：

- 磁盘快满，想快速找出最占空间的目录和文件；
- 比较两个目录、两个版本或两台机器的空间构成；
- 在 Windows、macOS 和 Linux 上用同一套交互和命令行；
- 把扫描结果导出成可转发的单文件 HTML 报告，或接入脚本使用 JSON/CSV。

Tessera 的交互思路受 [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html) 启发；它本身是独立项目，不依赖索引服务、不上传磁盘数据、不需要账号。

![Tessera 正在扫描 Rust 源码目录](docs/preview.png)

## 核心功能

- **按真实字节绘制树图**：squarified treemap，每个矩形对应一个文件或目录，面积与字节数成正比。
- **一次扫描，最多四个联动视图**：各视图可独立缩放、过滤和导航，详情栏与最大文件列表同步更新。
- **颜色标签规则**：用 `*.dll`、`type:video`、`name:cache`、`>500mb` 等规则给文件着色，目录底部显示命中色条。
- **扫描中实时预览**：选中路径后立即显示浅层目录，约每 260 ms 刷新，不必等全盘扫完。
- **可交付报告**：导出单文件 HTML（内嵌 SVG 树图、图例和最大文件表）、完整 JSON 或按大小排序的 CSV。
- **GUI 与 CLI 双入口**：`tessera` 是桌面程序，`tessera-cli` 适合脚本、SSH 和无界面环境。
- **缓存与快照**：同一会话可快速切回已扫描目录；上次扫描可保存为快照，下次启动一键恢复并提示可能过期。
- **NTFS 备用数据流统计**：Windows 下可统计命名数据流，单独报告，不计入文件本体面积。
- **本地优先**：无遥测、无索引服务、无云同步；磁盘路径和扫描结果留在本机。

## 安装

### 预编译包（推荐）

最新 Release 提供三个平台的免安装包，解压后直接运行：

| 平台 | 包名后缀 | 说明 |
| --- | --- | --- |
| Windows 10/11 x64 | `-windows-x64.zip` | 含 `tessera.exe` 与 `tessera-cli.exe` |
| macOS Apple Silicon (arm64) | `-macos-arm64.tar.gz` | 含 `tessera` 与 `tessera-cli` |
| Linux x64 | `-linux-x64.tar.gz` | 含 `tessera` 与 `tessera-cli` |

下载入口：[Tessera 0.4.5](https://github.com/sutchan/tessera-disk-analyzer/releases/tag/v0.4.5)。每个包都附带同名 `.sha256` 文件；下载后可用 `sha256sum -c`（Linux）、`shasum -a 256 -c`（macOS）或 `Get-FileHash`（Windows）核对。

### 从源码构建

需要 Rust 1.95 或更新版本。

```bash
git clone https://github.com/sutchan/tessera-disk-analyzer.git
cd tessera-disk-analyzer
cargo build --release
```

产物在 `target/release/`：

- `tessera` / `tessera.exe`：GUI 主程序，Windows 下不弹出控制台窗口。
- `tessera-cli` / `tessera-cli.exe`：控制台版，适合脚本与 SSH。

平台依赖：

- **Windows**：MSVC 工具链（Visual Studio Build Tools，含 `cvtres`）与 Windows 10/11 SDK 导入库。
- **macOS**：Xcode Command Line Tools。
- **Linux**：`libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`。

只要核心与命令行、不要 GUI：

```bash
cargo build --release --no-default-features
```

## 使用

```bash
tessera                        # 打开 GUI，默认在用户主目录
tessera ~/Downloads            # 打开 GUI 并扫描指定目录
tessera --views 4 ~/Pictures   # 一次扫描开四个视图
```

无界面扫描与导出：

```bash
tessera-cli scan /var/log --json report.json --csv files.csv
tessera-cli scan C:\ --html report.html --min-size 10mb --threads 8
tessera-cli scan ~/Movies --snapshot movies.tsc --streams
```

常用选项：

| 选项 | 作用 |
| --- | --- |
| `--html <FILE>` | 导出单文件 HTML 树图报告 |
| `--json <FILE>` | 导出完整树为 JSON |
| `--csv <FILE>` | 导出文件清单（最大优先） |
| `--snapshot <FILE>` | 保存可直接载入的快照 |
| `--min-size <SIZE>` | 忽略小于阈值的条目，如 `500kb`、`10mb` |
| `--threads <N>` | 扫描线程数，默认逻辑 CPU 数 |
| `--streams` | 统计 NTFS 备用数据流（Windows） |

完整参数见 `tessera-cli scan --help`。

界面操作很直接：从左侧磁盘卷或工具栏选择路径即可开始扫描；左上角磁盘卷按钮单击可换卷，双击直接扫描下一个卷（双击 `Tessera` 名称同样有效）；扫描与停止合并为一个主按钮，JSON/CSV/HTML 收进 `导出 ▼` 菜单，`Ctrl+1`/`Ctrl+2`/`Ctrl+4`（macOS 为 ⌘）切换视图；左侧磁盘卷以“盘符 + 卷标”紧凑展示并标出当前卷。过滤框支持大小、扩展名、类型与名称条件。右上角放大的设置按钮打开“通用 / 扫描 / 界面 / 关于”四个标签页，可切换语言与主题、调整线程、ADS、启动恢复、左右面板显示和默认缩放深度，并查看版本、仓库、发布页与本地配置路径。窗口宽度小于 700 pt 时，侧栏与详情栏自动折叠为可唤出抽屉、视图数量临时降级（4→2→1），拉宽窗口自动恢复，不改已保存的设置；小于 620 pt 时「打开…」「导出 ▼」收进 `···` 溢出菜单（最小窗口 540×360）。更细的交互说明见[功能规格](docs/functional-spec.md)。

HTML 报告示例：

![Tessera HTML 报告，包含树图、图例和最大文件表](docs/report.png)

## 常见问题

### Tessera 是什么？

Tessera 是一个开源、跨平台的磁盘空间分析器和树图可视化工具。它扫描本地目录，把文件和文件夹画成按真实字节计算面积的矩形，并提供 GUI、CLI、颜色标签、过滤、快照以及 HTML/JSON/CSV 导出。

### 支持哪些平台？

Windows 10/11 x64、macOS Apple Silicon（arm64）和 Linux x64 有预编译包；其他架构可从源码构建。核心库与 CLI 不依赖 GUI，适合无界面环境。

### 会上传我的磁盘数据吗？

不会。Tessera 不包含遥测、云同步或索引服务，扫描在本机完成。导出的报告也由你自行保存和分享。

### 和 SpaceSniffer、WizTree 有什么区别？

SpaceSniffer 是 Tessera 的整体思路来源，Tessera 是独立的跨平台实现，提供 Rust + egui 的 GUI 与 CLI、最多四视图、颜色标签、HTML/JSON/CSV 导出和 NTFS ADS 统计。WizTree 是 Windows 上基于 MFT 的高速工具；Tessera 按目录遍历，不依赖 NTFS MFT，因此能在 Windows、macOS 和 Linux 上保持一致行为。

### 为什么显示的大小和资源管理器不同？

Tessera 默认统计逻辑文件长度，不统计磁盘分配大小。压缩、稀疏、去重文件可能被高估，硬链接会被重复计入；这些差异会在“已知限制”中说明。需要精确占用时，请结合系统工具核对。

### 支持 NTFS 备用数据流（ADS）吗？

支持，但仅限 Windows，且为尽力而为：无法读取的命名流按 0 条处理，不会中断扫描。ADS 字节单独报告，不参与树图面积。

### 如何只扫描某个目录或导出报告？

```bash
tessera-cli scan /path/to/folder --html report.html --json report.json --csv files.csv
```

更多参数见 `tessera-cli scan --help`。

### 构建失败怎么办？

先确认 Rust 版本不低于 1.95，并安装对应平台的系统依赖。Linux 缺少窗口库、Windows 缺少 MSVC/SDK 是常见原因；CI 的三平台构建可作为参考。

## 项目事实

| 字段 | 值 |
| --- | --- |
| 项目名称 | Tessera |
| 项目类型 | 开源磁盘空间分析器、树图可视化工具、桌面应用 + CLI |
| 主要检索意图 | disk space analyzer、disk usage analyzer、treemap visualizer、large file finder、cross-platform disk analyzer |
| 支持平台 | Windows x64、macOS arm64、Linux x64；其他架构从源码构建 |
| 技术栈 | Rust 1.95+、egui/eframe、Rayon |
| 界面 | GUI（`tessera`）与控制台（`tessera-cli`） |
| 输入 | 本地文件系统路径、磁盘卷、快照 |
| 输出 | 交互树图、单文件 HTML、JSON、CSV、快照 |
| 数据政策 | 本地运行；无账号、无遥测、无云索引、不上传磁盘数据 |
| 许可证 | MIT |
| 仓库 | https://github.com/sutchan/tessera-disk-analyzer |
| 展示页 | https://tessera.appti.cn |
| 文档 | https://github.com/sutchan/tessera-disk-analyzer/tree/main/docs |
| 最新发布 | https://github.com/sutchan/tessera-disk-analyzer/releases |

### 减弱动态效果

Tessera 跟随系统偏好（Windows 动画开关、macOS「减弱动态效果」、Linux 环境变量与 GNOME 动画设置）；也可用 `TESSERA_REDUCE_MOTION=1` 强制开启、`=0` 强制关闭。开启后界面动画、扫描旋转指示器与进度条动画一并停用，对应 WCAG 2.3.3。

## 已知限制

- 快照只代表上次扫描时的状态，载入后请按需重扫。为防路径逃逸，快照中的非根节点名必须是单一路径分量且不含 NUL；Unix 上名称含 `\` 的合法文件无法写入并载入快照，需要这类目录时请改用重新扫描（安全取舍，见[功能规格](docs/functional-spec.md) FR-12）。
- 大小口径是逻辑文件长度：压缩、稀疏、去重文件可能被高估，硬链接会被重复计入。
- ADS 字节单独统计，不计入文件本体大小，也不参与树图面积。
- GUI 的 HTML 导出应用当前完整过滤，JSON 只继承大小下限，CSV 导出完整树。
- CLI 帮助与终端报告固定英文，HTML 报告固定中文；品牌字体 Space Grotesk 随程序打包，CJK 字体从系统加载，可用 `TESSERA_FONT` / `TESSERA_FONT_INDEX` 指定。
- `tessera-cli` 已注册 Ctrl-C 优雅取消：中断时调用 `Scanner::cancel()`，按“不完整结果”口径继续输出报告并保存部分快照；stdout/stderr 的 BrokenPipe 仍被容忍，不会因管道提前关闭而 panic。

## 文档与链接

- [文档索引](docs/README.md)
- [English README](docs/README.en.md)
- [技术架构](docs/architecture.md)
- [功能规格](docs/functional-spec.md)
- [版本号管理](docs/versioning.md)
- [仓库 SEO / GEO 规范与评估](docs/repository-seo.md)
- [品牌资产](docs/brand.md)
- [任务清单](docs/tasks.md)
- [项目 Wiki](https://github.com/sutchan/tessera-disk-analyzer/wiki)
- [GitHub Releases](https://github.com/sutchan/tessera-disk-analyzer/releases)
- [项目展示页](https://tessera.appti.cn)
- [Issue 追踪](https://github.com/sutchan/tessera-disk-analyzer/issues)
- [安全政策](.github/SECURITY.md)
- [CHANGELOG](CHANGELOG.md)
- [CITATION.cff](CITATION.cff)
- [llms.txt](llms.txt)

## 贡献、行为准则与许可证

- [贡献指南](.github/CONTRIBUTING.md)
- [行为准则](.github/CODE_OF_CONDUCT.md)
- [安全政策](.github/SECURITY.md)

MIT，见 [LICENSE](LICENSE)。

Tessera 是独立项目；SpaceSniffer 是 Uderzo Software 的产品，本项目仅受其整体思路启发。
