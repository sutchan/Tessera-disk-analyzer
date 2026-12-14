#!/usr/bin/env python3
"""构建 Windows MSI 安装包（WiX v3 工具集）。

用法：
    python scripts/build_msi.py --bin-dir target/x86_64-pc-windows-msvc/release \
        --version 0.4.4 --out dist/tessera-0.4.4-windows-x64.msi

依赖：
    candle.exe / light.exe（WiX v3）。查找顺序：
        1. 环境变量 WIX_BIN 指向的目录
        2. PATH
        3. 常见安装目录（Program Files (x86)\\WiX Toolset v3.x\\bin）

可选签名（环境变量存在时启用）：
    WINDOWS_CERTIFICATE_B64     PFX 证书的 base64 内容
    WINDOWS_CERTIFICATE_PASSWORD PFX 口令
    WINDOWS_TIMESTAMP_URL       RFC 3161 时间戳服务地址（默认 DigiCert）
"""

from __future__ import annotations

import argparse
import sys
import tempfile
from pathlib import Path

from msi_support import (
    ICON_PATH,
    REPO_ROOT,
    UPGRADE_CODE,
    WXS_PATH,
    find_wix_bin,
    msi_version,
    run_command,
    sign_with_signtool,
    stage_payload,
    write_license_rtf,
)


def use_utf8_console() -> None:
    """把标准输出切到 UTF-8。

    Windows 控制台默认编码可能是 cp936/cp1252，直接打印中文会抛
    UnicodeEncodeError；CI Runner 上尤其明显。
    """
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if reconfigure is not None:
            reconfigure(encoding="utf-8", errors="replace")



def build_msi(args: argparse.Namespace) -> Path:
    """执行完整的 MSI 构建流程。"""
    wix_bin = find_wix_bin()
    print(f"[msi] 使用 WiX 工具目录：{wix_bin}")

    bin_dir = Path(args.bin_dir).resolve()
    version = msi_version(args.version)
    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as tmp:
        tmp_path = Path(tmp)
        stage = tmp_path / "payload"
        obj_dir = tmp_path / "obj"
        obj_dir.mkdir(parents=True, exist_ok=True)
        stage_payload(bin_dir, stage)

        license_rtf = tmp_path / "LICENSE.rtf"
        write_license_rtf((REPO_ROOT / "LICENSE").read_text(encoding="utf-8"), license_rtf)

        wixobj = obj_dir / "main.wixobj"
        candle = [
            str(wix_bin / "candle.exe"),
            "-nologo",
            "-arch",
            "x64",
            "-ext",
            str(wix_bin / "WixUIExtension.dll"),
            f"-dProductVersion={version}",
            f"-dBinDir={stage}",
            f"-dIconPath={ICON_PATH}",
            f"-dUpgradeCode={UPGRADE_CODE}",
            "-out",
            str(wixobj),
            str(WXS_PATH),
        ]
        run_command(candle, "编译 WiX 对象")

        light = [
            str(wix_bin / "light.exe"),
            "-nologo",
            "-ext",
            str(wix_bin / "WixUIExtension.dll"),
            # ICE61 只在允许同版本升级时告警，属于预期行为，予以抑制。
            "-sice:ICE61",
            f"-dWixUILicenseRtf={license_rtf}",
            "-out",
            str(out),
            str(wixobj),
        ]
        run_command(light, "链接 MSI")

    sign_with_signtool(out)
    print(f"[msi] 产物：{out}（{out.stat().st_size} 字节）")
    return out


def main() -> None:
    use_utf8_console()
    parser = argparse.ArgumentParser(description="构建 Tessera Windows MSI 安装包")
    parser.add_argument("--bin-dir", required=True, help="已构建二进制目录")
    parser.add_argument("--version", required=True, help="语义版本号，例如 0.4.4")
    parser.add_argument("--out", required=True, help="输出 MSI 路径")
    build_msi(parser.parse_args())


if __name__ == "__main__":
    main()
