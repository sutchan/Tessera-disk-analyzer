#!/usr/bin/env python3
"""DEB 打包的格式支撑：ar 归档、tar 成员、md5sums 与文件树收集。

被 `scripts/build_deb.py` 调用；单独成模块以保持主脚本职责单一、篇幅可控。
"""

from __future__ import annotations

import gzip
import hashlib
import io
import tarfile
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

ARCH_ALIASES = {
    "x86_64": "amd64",
    "amd64": "amd64",
    "aarch64": "arm64",
    "arm64": "arm64",
}

DESKTOP_ENTRY = """[Desktop Entry]
Type=Application
Name=Tessera
GenericName=Disk Space Analyzer
Comment=See where your disk space went.
Exec=tessera
Icon=tessera
Terminal=false
Categories=System;Filesystem;Utility;
StartupNotify=true
"""

COPYRIGHT_TEMPLATE = """Tessera is distributed under the MIT License.

Upstream project: https://github.com/sutchan/Tessera-disk-analyzer
Homepage:         https://tessera.appti.cn

Full license text:
{license}
"""

# 一个归档成员：(归档内路径, 内容, 权限位)
Member = tuple[str, bytes, int]


def ar_member(name: str, data: bytes) -> bytes:
    """按 ar 归档格式打包一个成员（名称需以 / 结尾表示普通文件）。"""
    header = (
        f"{name + '/':<16}"
        f"{int(time.time()):<12}"
        f"{'0':<6}"
        f"{'0':<6}"
        f"{'100644':<8}"
        f"{len(data):<10}"
        "`\n"
    ).encode("ascii")
    padding = b"\n" if len(data) % 2 else b""
    return header + data + padding


def build_tar_gz(members: list[Member]) -> bytes:
    """把成员列表写成 gzip 压缩的 tar。"""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w") as tar:
        for name, payload, mode in members:
            info = tarfile.TarInfo(name=name)
            info.size = len(payload)
            info.mode = mode
            info.mtime = int(time.time())
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            tar.addfile(info, io.BytesIO(payload))
    return gzip.compress(raw.getvalue(), compresslevel=9)


def md5sums_text(members: list[Member]) -> bytes:
    """生成 control.tar.gz 中的 md5sums（路径去掉前导 ./，与 dpkg 约定一致）。"""
    lines = []
    for name, payload, _mode in members:
        digest = hashlib.md5(payload).hexdigest()
        lines.append(f"{digest}  {name.lstrip('./')}\n")
    return "".join(lines).encode("utf-8")


def collect_binaries(bin_dir: Path) -> list[Member]:
    """收集可执行文件。"""
    members: list[Member] = []
    for name, target in (("tessera", "/usr/bin/tessera"), ("tessera-cli", "/usr/bin/tessera-cli")):
        source = bin_dir / name
        if not source.is_file():
            raise SystemExit(f"缺少构建产物：{source}")
        members.append((f".{target}", source.read_bytes(), 0o755))
    return members


def collect_desktop_entry() -> list[Member]:
    """收集桌面启动器。"""
    return [("./usr/share/applications/tessera.desktop", DESKTOP_ENTRY.encode("utf-8"), 0o644)]


def collect_icons() -> list[Member]:
    """收集 hicolor 各尺寸图标。"""
    members: list[Member] = []
    icon_dir = REPO_ROOT / "assets" / "brand"
    for size in (16, 32, 48, 64, 128, 256, 512):
        source = icon_dir / f"tessera-icon-{size}.png"
        if source.is_file():
            target = f"./usr/share/icons/hicolor/{size}x{size}/apps/tessera.png"
            members.append((target, source.read_bytes(), 0o644))
    return members


def collect_docs() -> list[Member]:
    """收集版权说明。"""
    license_text = (REPO_ROOT / "LICENSE").read_text(encoding="utf-8")
    body = COPYRIGHT_TEMPLATE.format(license=license_text).encode("utf-8")
    return [("./usr/share/doc/tessera/copyright", body, 0o644)]


def collect_payload(bin_dir: Path) -> list[Member]:
    """收集 DEB data.tar.gz 的完整文件树。"""
    return collect_binaries(bin_dir) + collect_desktop_entry() + collect_icons() + collect_docs()


def build_control(version: str, arch: str) -> bytes:
    """生成 control 文件内容。"""
    description = (
        "Tessera analyses disk usage and renders an interactive treemap.\n"
        " Scans run locally: no telemetry, no uploads, no account required."
    )
    control = (
        "Package: tessera\n"
        f"Version: {version}\n"
        "Section: utils\n"
        "Priority: optional\n"
        f"Architecture: {arch}\n"
        "Maintainer: Tessera Project <noreply@tessera.appti.cn>\n"
        "Homepage: https://tessera.appti.cn\n"
        f"Description: {description}\n"
    )
    return control.encode("utf-8")
