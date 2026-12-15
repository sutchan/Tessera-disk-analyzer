#!/usr/bin/env python3
"""核验三项外部门禁是否就绪，供管理员完成 Web UI 操作后一键复核。

检查项：Wiki 首帖是否已创建、社交预览 og:image 是否已切换、签名/公证
Secrets 是否已注入。只读，不修改仓库；凭据仅从本机 git credential 或
GITHUB_TOKEN 环境变量读取，绝不打印 token 本身。

用法：
    py -3 scripts/check_external_gates.py            # 人类可读报告
    py -3 scripts/check_external_gates.py --json     # 结构化结果
    GITHUB_TOKEN=xxx py -3 scripts/check_external_gates.py

退出码：0 = 三项全就绪；1 = 仍有阻塞项。
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path
from typing import Optional

REPO = "sutchan/Tessera-disk-analyzer"
WIKI_URL = f"https://github.com/{REPO}.wiki.git"
REPO_PAGE = f"https://github.com/{REPO}"
SECRETS_API = f"https://api.github.com/repos/{REPO}/actions/secrets"
SIGN_SECRETS = (
    "WINDOWS_CERTIFICATE_B64",
    "WINDOWS_CERTIFICATE_PASSWORD",
    "APPLE_CERT_P12_BASE64",
    "APPLE_CERT_PASSWORD",
    "APPLE_ID",
    "APPLE_TEAM_ID",
    "APPLE_APP_SPECIFIC_PASSWORD",
)
PROXY = os.environ.get("HTTPS_PROXY") or os.environ.get("https_proxy")


def get_token() -> Optional[str]:
    """优先用环境变量，其次读 git credential manager 的 github.com 凭据。"""
    env = os.environ.get("GITHUB_TOKEN")
    if env:
        return env
    try:
        proc = subprocess.run(
            ["git", "credential", "fill"],
            input="protocol=https\nhost=github.com\n\n",
            capture_output=True,
            text=True,
            timeout=30,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    for line in proc.stdout.splitlines():
        if line.startswith("password="):
            return line.split("=", 1)[1]
    return None


def build_opener(token: Optional[str]):
    """构造带代理与可选 Bearer 认证的 urllib opener。"""
    handlers = []
    if PROXY:
        handlers.append(urllib.request.ProxyHandler({"http": PROXY, "https": PROXY}))
    else:
        handlers.append(urllib.request.ProxyHandler({}))
    opener = urllib.request.build_opener(*handlers)
    if token:
        opener.addheaders = [("Authorization", f"Bearer {token}"),
                             ("User-Agent", "tessera-gate-check")]
    return opener


def fetch_text(opener, url: str) -> str:
    with opener.open(url, timeout=45) as response:
        return response.read().decode("utf-8", "replace")


def check_wiki(token: Optional[str]) -> dict:
    """Wiki 首帖创建后 wiki.git 才存在；ls-remote 成功即视为已初始化。"""
    url = WIKI_URL
    if token:
        url = WIKI_URL.replace("https://", f"https://{token}@")
    proxy_args = ["-c", f"http.proxy={PROXY}", "-c", f"https.proxy={PROXY}"] if PROXY else []
    try:
        proc = subprocess.run(
            ["git", *proxy_args, "ls-remote", url, "HEAD"],
            capture_output=True,
            text=True,
            timeout=45,
        )
        ready = proc.returncode == 0 and bool(proc.stdout.strip())
        detail = "wiki 仓库已存在，可推送 docs/wiki/" if ready else "wiki.git 返回 404，首帖未创建"
    except (OSError, subprocess.SubprocessError) as exc:
        ready, detail = False, f"ls-remote 失败: {type(exc).__name__}"
    return {"gate": "wiki_first_page", "ready": ready, "detail": detail}


def check_og_image(opener) -> dict:
    """远端 og:image 不再是 repository-images 旧图即视为已上传新预览图。"""
    try:
        html = fetch_text(opener, REPO_PAGE)
    except (urllib.error.URLError, OSError) as exc:
        return {"gate": "social_preview", "ready": False,
                "detail": f"抓取仓库页失败: {type(exc).__name__}"}
    match = re.search(r'<meta property="og:image" content="([^"]+)"', html)
    if not match:
        return {"gate": "social_preview", "ready": False, "detail": "未找到 og:image"}
    url = match.group(1)
    ready = "repository-images.githubusercontent.com" not in url
    label = "已切换为自定义预览图" if ready else "仍指向旧版预览图"
    return {"gate": "social_preview", "ready": ready,
            "detail": f"{label}: {url}"}


def check_secrets(opener, token: Optional[str]) -> dict:
    """检查 7 个签名/公证 Secrets 是否齐全；token 缺失时给出明确提示。"""
    if not token:
        return {"gate": "signing_secrets", "ready": False,
                "detail": "无 token，无法读取 Secrets 元数据（需 repo 权限）"}
    try:
        payload = json.loads(fetch_text(opener, SECRETS_API))
    except (urllib.error.URLError, OSError, json.JSONDecodeError) as exc:
        return {"gate": "signing_secrets", "ready": False,
                "detail": f"读取 Secrets 失败: {type(exc).__name__}"}
    names = {item["name"] for item in payload.get("secrets", [])}
    missing = [name for name in SIGN_SECRETS if name not in names]
    ready = not missing
    detail = "7 项签名/公证凭据齐全" if ready else f"缺失 {len(missing)} 项: {', '.join(missing)}"
    return {"gate": "signing_secrets", "ready": ready, "detail": detail}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="输出 JSON")
    args = parser.parse_args()

    token = get_token()
    opener = build_opener(token)
    results = [check_wiki(token), check_og_image(opener), check_secrets(opener, token)]

    if args.json:
        print(json.dumps(results, ensure_ascii=False, indent=2))
    else:
        print("Tessera 外部门禁核验")
        for item in results:
            flag = "OK  " if item["ready"] else "BLOCK"
            print(f"  [{flag}] {item['gate']}: {item['detail']}")
        pending = [item["gate"] for item in results if not item["ready"]]
        print("结论：" + ("三项全部就绪" if not pending else f"仍阻塞: {', '.join(pending)}"))
    return 0 if all(item["ready"] for item in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
