#!/usr/bin/env python3
"""构建 Linux DEB 安装包（纯 Python 实现，不依赖 dpkg-deb）。

用法：
    python scripts/build_deb.py --bin-dir target/x86_64-unknown-linux-gnu/release \
        --version 0.4.4 --arch amd64 --out dist/tessera-0.4.4-linux-x64.deb

DEB 结构为标准 ar 归档：
    debian-binary     版本标记，内容固定为 "2.0"
    control.tar.gz    包元数据（control、md5sums）
    data.tar.gz       文件树

之所以不调用 dpkg-deb：Windows 开发机没有该工具，用纯 Python 实现可让本地
与 CI 产出完全一致。
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import io
import shutil
import subprocess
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


def write_tar_gz(entries: list[tuple[str, bytes]], path: Path) -> None:
    """把 (归档内路径, 内容) 列表写成 gzip 压缩的 tar。"""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w") as tar:
        for name, payload in entries:
            info = tarfile.TarInfo(name=name)
            info.size = len(payload)
            info.mode = 0o755 if name.endswith("tessera") or name.endswith("tessera-cli") else 0o644
            info.mtime = int(time.time())
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            tar.addfile(info, io.BytesIO(payload))
    path.write_bytes(gzip.compress(raw.getvalue(), compresslevel=9))


def collect_payload(bin_dir: Path) -> list[tuple[str, bytes]]:
    """收集 DEB data.tar.gz 中的文件树。"""
    entries: list[tuple[str, bytes]] = []
    for name, target in (("tessera", "/usr/bin/tessera"), ("tessera-cli", "/usr/bin/tessera-cli")):
        source = bin_dir / name
        if not source.is_file():
            raise SystemExit(f"缺少构建产物：{source}")
        entries.append((f".{target}", source.read_bytes()))
    entries.append(("./usr/share/applications/tessera.desktop", DESKTOP_ENTRY.encode("utf-8")))
    return entries


def collect_icons() -> list[tuple[str, bytes]]:
    """收集 hicolor 尺寸下的图标。"""
    icons: list[tuple[str, bytes]] = []
    icon_dir = REPO_ROOT / "assets" / "brand"
    for size in (16, 32, 48, 64, 128, 256, 512):
        source = icon_dir / f"tessera-icon-{size}.png"
        if source.is_file():
            icons.append((f"./usr/share/icons/hicolor/{size}x{size}/apps/tessera.png", source.read_bytes()))
    return icons


def build_control(version: str, arch: str) -> tuple[str, bytes]:
    """生成 control 文件内容。"""
    license_text = (REPO_ROOT / "LICENSE").read_text(encoding="utf-8")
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
    copyright_text = COPYRIGHT_TEMPLATE.format(license=license_text)
    return control, copyright_text.encode("utf-8")


def build_deb(args: argparse.Namespace) -> Path:
    """执行完整的 DEB 构建流程。"""
    bin_dir = Path(args.bin_dir).resolve()
    version = args.version
    arch = ARCH_ALIASES.get(args.arch, args.arch)
    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)

    payload = collect_payload(bin_dir) + collect_icons()
    control, copyright_text = build_control(version, arch)

    md5_lines = []
    for name, data in payload:
        digest = hashlib.md5(data).hexdigest()
        md5_lines.append(f"{digest}  {name.lstrip('.')}\n")
    control_entries = [
        ("./control", control.encode("utf-8")),
        ("./md5sums", "".join(md5_lines).encode("utf-8")),
    ]

    data_tar = io.BytesIO()
    with tarfile.open(fileobj=data_tar, mode="w") as tar:
        for name, data in payload:
            info = tarfile.TarInfo(name=name)
            info.size = len(data)
            info.mode = 0o755 if "/bin/" in name else 0o644
            info.mtime = int(time.time())
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            tar.addfile(info, io.BytesIO(data))
        copyright_entry = ("./usr/share/doc/tessera/copyright", copyright_text)
        info = tarfile.TarInfo(name=copyright_entry[0])
        info.size = len(copyright_entry[1])
        info.mode = 0o644
        info.mtime = int(time.time())
        info.uid = 0
        info.gid = 0
        info.uname = "root"
        info.gname = "root"
        tar.addfile(info, io.BytesIO(copyright_entry[1]))

    control_raw = io.BytesIO()
    with tarfile.open(fileobj=control_raw, mode="w") as tar:
        for name, data in control_entries:
            info = tarfile.TarInfo(name=name)
            info.size = len(data)
            info.mode = 0o644
            info.mtime = int(time.time())
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            tar.addfile(info, io.BytesIO(data))

    archive = io.BytesIO()
    archive.write(b"!<arch>\n")
    archive.write(ar_member("debian-binary", b"2.0\n"))
    archive.write(ar_member("control.tar.gz", gzip.compress(control_raw.getvalue(), compresslevel=9)))
    archive.write(ar_member("data.tar.gz", gzip.compress(data_tar.getvalue(), compresslevel=9)))
    out.write_bytes(archive.getvalue())

    print(f"[deb] 产物：{out}（{out.stat().st_size} 字节，架构 {arch}）")
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description="构建 Tessera Linux DEB 安装包")
    parser.add_argument("--bin-dir", required=True, help="已构建二进制目录")
    parser.add_argument("--version", required=True, help="语义版本号，例如 0.4.4")
    parser.add_argument("--arch", default="x86_64", help="目标架构（x86_64 / aarch64）")
    parser.add_argument("--out", required=True, help="输出 DEB 路径")
    build_deb(parser.parse_args())


if __name__ == "__main__":
    main()
