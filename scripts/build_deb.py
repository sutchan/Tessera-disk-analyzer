#!/usr/bin/env python3
"""构建 Linux DEB 安装包（纯 Python 实现，不依赖 dpkg-deb）。

用法：
    python scripts/build_deb.py --bin-dir target/x86_64-unknown-linux-gnu/release \
        --version 0.4.4 --arch x86_64 --out dist/tessera-0.4.4-linux-x64.deb

DEB 结构为标准 ar 归档：
    debian-binary     版本标记，内容固定为 "2.0"
    control.tar.gz    包元数据（control、md5sums）
    data.tar.gz       文件树

之所以不调用 dpkg-deb：Windows 开发机没有该工具，用纯 Python 实现可让本地
与 CI 产出完全一致。
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from deb_format import (
    ARCH_ALIASES,
    Member,
    ar_member,
    build_control,
    build_tar_gz,
    collect_payload,
    md5sums_text,
)


def use_utf8_console() -> None:
    """把标准输出切到 UTF-8，避免在非 UTF-8 控制台上打印中文报错。"""
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if reconfigure is not None:
            reconfigure(encoding="utf-8", errors="replace")



def build_deb(args: argparse.Namespace) -> Path:
    """执行完整的 DEB 构建流程。"""
    bin_dir = Path(args.bin_dir).resolve()
    version = args.version
    arch = ARCH_ALIASES.get(args.arch, args.arch)
    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)

    payload = collect_payload(bin_dir)
    control_members: list[Member] = [
        ("./control", build_control(version, arch), 0o644),
        ("./md5sums", md5sums_text(payload), 0o644),
    ]

    archive = bytearray(b"!<arch>\n")
    archive += ar_member("debian-binary", b"2.0\n")
    archive += ar_member("control.tar.gz", build_tar_gz(control_members))
    archive += ar_member("data.tar.gz", build_tar_gz(payload))
    out.write_bytes(bytes(archive))

    print(f"[deb] 产物：{out}（{out.stat().st_size} 字节，架构 {arch}）")
    return out


def main() -> None:
    use_utf8_console()
    parser = argparse.ArgumentParser(description="构建 Tessera Linux DEB 安装包")
    parser.add_argument("--bin-dir", required=True, help="已构建二进制目录")
    parser.add_argument("--version", required=True, help="语义版本号，例如 0.4.4")
    parser.add_argument("--arch", default="x86_64", help="目标架构（x86_64 / aarch64）")
    parser.add_argument("--out", required=True, help="输出 DEB 路径")
    build_deb(parser.parse_args())


if __name__ == "__main__":
    main()
