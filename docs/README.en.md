<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../assets/brand/tessera-logo-light.png">
    <img src="../assets/brand/tessera-logo-dark.png" width="380" alt="Tessera — cross-platform disk space analyzer">
  </picture>
</p>

# Tessera — Cross-platform disk space analyzer

**See where your disk space went.**<br>
**Tessera is an open-source disk space analyzer and treemap visualizer for Windows, macOS and Linux.** Built with Rust + egui, with both a GUI and a CLI, fully local.

English | [简体中文](../README.md)

[![CI](https://github.com/sutchan/tessera-disk-analyzer/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sutchan/tessera-disk-analyzer/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/sutchan/tessera-disk-analyzer?sort=semver)](https://github.com/sutchan/tessera-disk-analyzer/releases)
[![License](https://img.shields.io/github/license/sutchan/tessera-disk-analyzer)](https://github.com/sutchan/tessera-disk-analyzer/blob/main/LICENSE)

**Contents:** [Overview](#overview) · [Features](#features) · [Install](#install) · [Usage](#usage) · [FAQ](#faq) · [Project facts](#project-facts) · [Links](#documentation-and-links) · [Contributing and licence](#contributing-code-of-conduct-and-licence)

## Overview

Tessera is an open-source, cross-platform, fully local **disk space analyzer** and **treemap visualizer**. It lays files and folders out as rectangles whose area is proportional to their real byte size, so large files, cache directories and space sinks are visible at a glance.

It is useful when you want to:

- find the folders and files consuming the most space on a full disk;
- compare the storage composition of two folders, two releases or two machines;
- use one interaction model and CLI on Windows, macOS and Linux;
- export a self-contained HTML report, or feed JSON/CSV into scripts.

Tessera's interaction model was inspired by [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html). It is an independent project: no indexing service, no telemetry, no account, and no upload of disk contents.

![Tessera scanning a Rust source tree](preview.png)

## Features

- **Byte-proportional treemaps**: squarified layout, one rectangle per file or folder, with area proportional to byte size.
- **One scan, up to four linked views**: each pane zooms, filters and navigates independently; details and largest-file lists stay in sync.
- **Colour-tag rules**: paint files by rules such as `*.dll`, `type:video`, `name:cache` or `>500mb`; matched folders show a colour strip.
- **Live preview while scanning**: shallow folder tiles appear immediately and refresh about every 260 ms, without waiting for the whole disk.
- **Shareable reports**: a self-contained HTML file with SVG treemap, legend and largest-files table, plus full JSON and size-sorted CSV export.
- **GUI and CLI**: `tessera` is the desktop app; `tessera-cli` is built for scripts, SSH and headless environments.
- **Cache and snapshots**: reopen scans from this session instantly; save the previous scan and restore it on launch with a clear stale-data warning.
- **NTFS alternate data streams**: count named streams on Windows, reported separately and excluded from treemap area.
- **Local first**: no telemetry, no indexing service, no cloud sync; paths and results stay on your machine.

## Install

### Prebuilt packages (recommended)

The latest release ships portable archives for three platforms:

| Platform | Asset suffix | Contents |
| --- | --- | --- |
| Windows 10/11 x64 | `-windows-x64.zip` | `tessera.exe` and `tessera-cli.exe` |
| macOS Apple Silicon (arm64) | `-macos-arm64.tar.gz` | `tessera` and `tessera-cli` |
| Linux x64 | `-linux-x64.tar.gz` | `tessera` and `tessera-cli` |

Download: [Tessera 0.4.4](https://github.com/sutchan/tessera-disk-analyzer/releases/tag/v0.4.4). Each archive has a matching `.sha256` file; verify it with `sha256sum -c` (Linux), `shasum -a 256 -c` (macOS) or `Get-FileHash` (Windows).

### Build from source

Rust 1.95 or newer is required.

```bash
git clone https://github.com/sutchan/tessera-disk-analyzer.git
cd tessera-disk-analyzer
cargo build --release
```

Build outputs in `target/release/`:

- `tessera` / `tessera.exe`: the GUI; Windows release builds open no console window.
- `tessera-cli` / `tessera-cli.exe`: the console binary, suitable for scripts and SSH.

Platform prerequisites:

- **Windows**: MSVC toolchain (Visual Studio Build Tools, including `cvtres`) and the Windows 10/11 SDK import libraries.
- **macOS**: Xcode Command Line Tools.
- **Linux**: `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`.

Build without the GUI (library and CLI only):

```bash
cargo build --release --no-default-features
```

## Usage

```bash
tessera                        # open the GUI at your home folder
tessera ~/Downloads            # open the GUI on a specific folder
tessera --views 4 ~/Pictures   # four views on one scan
```

Headless scan and export:

```bash
tessera-cli scan /var/log --json report.json --csv files.csv
tessera-cli scan C:\ --html report.html --min-size 10mb --threads 8
tessera-cli scan ~/Movies --snapshot movies.tsc --streams
```

Common options:

| Option | Meaning |
| --- | --- |
| `--html <FILE>` | Write a self-contained HTML treemap report |
| `--json <FILE>` | Write the full tree as JSON |
| `--csv <FILE>` | Write one row per file, largest first |
| `--snapshot <FILE>` | Save a snapshot the GUI can reopen |
| `--min-size <SIZE>` | Ignore entries below `500kb`, `10mb`, … |
| `--threads <N>` | Scanner threads, defaulting to logical CPUs |
| `--streams` | Count NTFS alternate data streams (Windows) |

See `tessera-cli scan --help` for the full set.

The interface is straightforward: pick a volume or path to start scanning; click the top-left volume chip to switch volumes, or double-click it (or the Tessera name) to scan the next volume directly. Scan and Stop share one primary button, the Export ▼ menu groups JSON, CSV and HTML, and `Ctrl+1` / `Ctrl+2` / `Ctrl+4` (⌘ on macOS) split the view; the sidebar lists volumes compactly as drive plus label and marks the active one. The filter box accepts size, extension, type and name conditions. The larger Settings button at the top-right opens General / Scanning / Interface / About tabs for language, theme, threads, ADS, restore-on-launch, panel visibility, default zoom depth, version, repository, releases and local config paths. Below 700 pt wide, the sidebar and details panel collapse into summonable drawers and the view count temporarily degrades (4→2→1); widening the window restores everything without changing saved settings. Below 620 pt, "Open…" and "Export ▼" move into a `···` overflow menu (minimum window 540×360). See the [functional specification](functional-spec.md) for details.

HTML report example:

![Tessera HTML report with treemap, legend and largest-files table](report.png)

## FAQ

### What is Tessera?

Tessera is an open-source, cross-platform disk space analyzer and treemap visualizer. It scans a local directory, draws files and folders as byte-proportional rectangles, and provides a GUI, CLI, colour tags, filters, snapshots and HTML/JSON/CSV export.

### Which platforms are supported?

Prebuilt packages are available for Windows 10/11 x64, macOS Apple Silicon (arm64) and Linux x64; other architectures can build from source. The core library and CLI do not require the GUI, so they work in headless environments.

### Does Tessera upload my disk data?

No. Tessera has no telemetry, cloud sync or indexing service; scans run locally. Exported reports stay wherever you save them.

### How is this different from SpaceSniffer or WizTree?

SpaceSniffer inspired Tessera's overall interaction model. Tessera is an independent cross-platform implementation with a Rust + egui GUI and CLI, up to four views, colour tags, HTML/JSON/CSV export and NTFS ADS accounting. WizTree is a Windows-focused tool built around the NTFS MFT; Tessera walks directories and does not depend on the MFT, so behaviour stays consistent across Windows, macOS and Linux.

### Why do the sizes differ from File Explorer?

Tessera reports logical file length by default, not allocated disk size. Compressed, sparse and deduplicated files can be overstated, and hard links are counted more than once; these limits are listed below. Use OS tools when you need exact allocated usage.

### Does it support NTFS alternate data streams?

Yes, on Windows only, and best-effort: unreadable named streams are treated as zero and never abort the scan. ADS bytes are reported separately and do not affect treemap area.

### How do I scan one folder and export reports?

```bash
tessera-cli scan /path/to/folder --html report.html --json report.json --csv files.csv
```

See `tessera-cli scan --help` for every option.

### The build failed. What should I check?

Confirm Rust 1.95 or newer and install the platform prerequisites. Missing Linux windowing libraries or a Windows MSVC/SDK setup are the usual causes; the three-platform CI build is a working reference.

## Project facts

| Field | Value |
| --- | --- |
| Project | Tessera |
| Type | Open-source disk space analyzer, treemap visualizer, desktop app + CLI |
| Search intents | disk space analyzer, disk usage analyzer, treemap visualizer, large file finder, cross-platform disk analyzer |
| Platforms | Windows x64, macOS arm64, Linux x64; other architectures from source |
| Stack | Rust 1.95+, egui/eframe, Rayon |
| Interfaces | GUI (`tessera`) and console (`tessera-cli`) |
| Inputs | Local filesystem paths, volumes, snapshots |
| Outputs | Interactive treemap, self-contained HTML, JSON, CSV, snapshots |
| Data policy | Local-only; no account, telemetry, cloud index or disk upload |
| Licence | MIT |
| Repository | https://github.com/sutchan/tessera-disk-analyzer |
| Showcase | https://tessera.appti.cn |
| Docs | https://github.com/sutchan/tessera-disk-analyzer/tree/main/docs |
| Releases | https://github.com/sutchan/tessera-disk-analyzer/releases |

## Known limitations

- A snapshot reflects the moment it was taken; rescan when you need fresh numbers.
- Sizes are logical file lengths: compressed, sparse and deduplicated files may be overstated, and hard links are counted more than once.
- ADS bytes are reported separately and do not affect treemap areas.
- GUI HTML export applies the full active filter, JSON only inherits its size floor, and CSV exports the full tree.
- CLI help and terminal reports are English-only, the HTML report is Chinese-only. The Space Grotesk brand font is bundled; CJK fonts come from the OS; use `TESSERA_FONT` / `TESSERA_FONT_INDEX` to override.
- `tessera-cli` installs a graceful Ctrl-C handler: an interrupted scan calls `Scanner::cancel()`, then continues through the existing "partial figures" report and snapshot path. Broken pipes on stdout/stderr are still tolerated and no longer panic.

## Documentation and links

- [Documentation index](README.md)
- [Chinese README](../README.md)
- [Architecture](architecture.md)
- [Functional specification](functional-spec.md)
- [Versioning](versioning.md)
- [Repository SEO / GEO policy and evaluation](repository-seo.md)
- [Brand assets](brand.md)
- [Tasks](tasks.md)
- [Project Wiki](https://github.com/sutchan/tessera-disk-analyzer/wiki)
- [GitHub Releases](https://github.com/sutchan/tessera-disk-analyzer/releases)
- [Project showcase](https://tessera.appti.cn)
- [Issue tracker](https://github.com/sutchan/tessera-disk-analyzer/issues)
- [Security policy](../.github/SECURITY.md)
- [CHANGELOG](../CHANGELOG.md)
- [CITATION.cff](../CITATION.cff)
- [llms.txt](../llms.txt)

## Contributing, code of conduct and licence

- [Contributing](../.github/CONTRIBUTING.md)
- [Code of Conduct](../.github/CODE_OF_CONDUCT.md)
- [Security policy](../.github/SECURITY.md)

MIT — see [LICENSE](../LICENSE).

Tessera is an independent project. SpaceSniffer is a separate product by Uderzo Software; only its general idea inspired this implementation.
