#!/usr/bin/env python3
"""MSI 构建的支撑能力：WiX 工具定位、版本转换、许可证 RTF、载荷暂存与签名。

被 `scripts/build_msi.py` 调用；单独成模块以保持主脚本职责单一、篇幅可控。
"""

from __future__ import annotations

import base64
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# 主升级标识必须长期稳定：变更会导致旧版本无法被识别为可升级。
UPGRADE_CODE = "{7A4E2C15-9B03-4D68-8F52-3C1D6E85A0B7}"

WIX_SEARCH_PATHS = [
    r"C:\Program Files (x86)\WiX Toolset v3.14\bin",
    r"C:\Program Files (x86)\WiX Toolset v3.11\bin",
    r"C:\Program Files (x86)\WiX Toolset v3.10\bin",
]

REPO_ROOT = Path(__file__).resolve().parent.parent
WXS_PATH = REPO_ROOT / "packaging" / "wix" / "main.wxs"
ICON_PATH = REPO_ROOT / "assets" / "brand" / "tessera.ico"


def find_wix_bin() -> Path:
    """定位包含 candle.exe 与 light.exe 的 WiX v3 工具目录。"""
    candidates: list[Path] = []
    env_bin = os.environ.get("WIX_BIN")
    if env_bin:
        candidates.append(Path(env_bin))
    which_candle = shutil.which("candle.exe") or shutil.which("candle")
    if which_candle:
        candidates.append(Path(which_candle).parent)
    candidates.extend(Path(p) for p in WIX_SEARCH_PATHS)
    for candidate in candidates:
        if (candidate / "candle.exe").is_file() and (candidate / "light.exe").is_file():
            return candidate
    raise SystemExit(
        "找不到 WiX v3 工具集（candle.exe / light.exe）。"
        "请安装 WiX v3.14 并用 WIX_BIN 指定其 bin 目录。"
    )


def msi_version(raw: str) -> str:
    """把语义版本转成 MSI 允许的三段数字版本号。"""
    parts: list[str] = []
    for chunk in raw.split("."):
        digits = ""
        for char in chunk:
            if not char.isdigit():
                break
            digits += char
        parts.append(str(int(digits or 0)))
    while len(parts) < 3:
        parts.append("0")
    numeric = [min(int(p), 255) for p in parts[:3]]
    return ".".join(str(p) for p in numeric)


def write_license_rtf(license_text: str, path: Path) -> None:
    """生成 WixUI 需要的许可证 RTF。"""
    body = license_text.replace("\\", r"\\").replace("{", r"\{").replace("}", r"\}")
    body = body.replace("\n", r"\par\n")
    rtf = (
        r"{\rtf1\ansi\ansicpg1252\deff0\deflang1033"
        r"{\fonttbl{\f0\fswiss Segoe UI;}}{\f0\fs18 "
        + body
        + r"\par\n}"
    )
    path.write_text(rtf, encoding="ascii", errors="replace")


def stage_payload(bin_dir: Path, stage: Path) -> None:
    """把需要安装的文件复制到暂存目录。"""
    stage.mkdir(parents=True, exist_ok=True)
    for name in ("tessera.exe", "tessera-cli.exe"):
        source = bin_dir / name
        if not source.is_file():
            raise SystemExit(f"缺少构建产物：{source}")
        shutil.copy2(source, stage / name)
    license_source = REPO_ROOT / "LICENSE"
    if not license_source.is_file():
        raise SystemExit("缺少 LICENSE 文件")
    shutil.copy2(license_source, stage / "LICENSE")


def run_command(command: list[str], label: str) -> None:
    """执行外部命令并在失败时输出完整日志。"""
    print(f"[msi] {label}: {' '.join(command)}")
    result = subprocess.run(command, capture_output=True, text=True)
    if result.stdout.strip():
        print(result.stdout.strip())
    if result.stderr.strip():
        print(result.stderr.strip(), file=sys.stderr)
    if result.returncode != 0:
        raise SystemExit(f"{label} 失败，退出码 {result.returncode}")


def sign_with_signtool(msi: Path) -> None:
    """使用 PFX 证书对 MSI 签名（仅在提供凭据时启用）。"""
    cert_b64 = os.environ.get("WINDOWS_CERTIFICATE_B64")
    password = os.environ.get("WINDOWS_CERTIFICATE_PASSWORD", "")
    if not cert_b64:
        print("[msi] 未提供 WINDOWS_CERTIFICATE_B64，跳过签名")
        return
    signtool = shutil.which("signtool.exe") or shutil.which("signtool")
    if not signtool:
        raise SystemExit("找不到 signtool，无法签名 MSI")
    timestamp = os.environ.get("WINDOWS_TIMESTAMP_URL", "http://timestamp.digicert.com")
    with tempfile.TemporaryDirectory() as tmp:
        pfx = Path(tmp) / "cert.pfx"
        pfx.write_bytes(base64.b64decode(cert_b64))
        command = [
            signtool,
            "sign",
            "/fd",
            "SHA256",
            "/td",
            "SHA256",
            "/tr",
            timestamp,
            "/f",
            str(pfx),
            "/p",
            password,
            str(msi),
        ]
        run_command(command, "签名 MSI")
