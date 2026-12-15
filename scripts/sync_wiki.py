#!/usr/bin/env python3
"""Wiki 首帖创建后，把 docs/wiki/ 源文件同步到 GitHub Wiki 仓库。

前置条件：管理员已在 GitHub Web UI 创建首个 Home 页面，使 REPO.wiki.git
存在；本脚本不尝试创建首帖（GitHub 无对应 API）。用法：

    py -3 scripts/sync_wiki.py            # 同步并推送
    py -3 scripts/sync_wiki.py --dry-run  # 仅预览将复制的文件

凭据从 git credential manager 或 GITHUB_TOKEN 读取，不打印 token。同步在
系统临时目录完成，结束后自动清理，不污染仓库根目录。
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Optional

REPO = "sutchan/Tessera-disk-analyzer"
WIKI_URL = f"https://github.com/{REPO}.wiki.git"
PROXY = os.environ.get("HTTPS_PROXY") or os.environ.get("https_proxy")


def get_token() -> Optional[str]:
    """优先用环境变量，其次读 git credential manager。"""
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


def git_args() -> list[str]:
    return ["-c", f"http.proxy={PROXY}", "-c", f"https.proxy={PROXY}"] if PROXY else []


def run(cmd: list[str], cwd: Path) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=120)


def source_files(root: Path) -> list[Path]:
    """只同步 docs/wiki 顶层的 Markdown，忽略 README 说明文件。"""
    wiki = root / "docs" / "wiki"
    return sorted(p for p in wiki.glob("*.md") if p.name != "README.md")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run", action="store_true", help="仅列出将同步的文件")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args()

    files = source_files(args.root)
    if not files:
        print("错误：docs/wiki/ 下没有可同步的 Markdown 文件")
        return 1
    names = ", ".join(p.name for p in files)
    if args.dry_run:
        print(f"将同步 {len(files)} 个文件：{names}")
        return 0

    token = get_token()
    if not token:
        print("错误：无 GitHub 凭据，请配置 git credential 或设置 GITHUB_TOKEN")
        return 1
    url = WIKI_URL.replace("https://", f"https://{token}@")
    tmp = Path(tempfile.mkdtemp(prefix="tessera-wiki-"))
    work = tmp / "wiki"
    clone = run(["git", *git_args(), "clone", url, str(work)], tmp)
    if clone.returncode != 0:
        print("错误：克隆 Wiki 失败。若返回 404，请先由管理员在 Web UI 创建 Home 首帖。")
        shutil.rmtree(tmp, ignore_errors=True)
        return 1

    try:
        for path in files:
            shutil.copy2(path, work / path.name)
        add = run(["git", *git_args(), "add", "-A"], work)
        if add.returncode != 0:
            print("错误：git add 失败")
            return 1
        diff = run(["git", *git_args(), "diff", "--cached", "--quiet"], work)
        if diff.returncode == 0:
            print("无变更，Wiki 已是最新")
            return 0
        commit = run(["git", *git_args(), "commit", "-m", "docs(wiki): sync versioned sources"], work)
        if commit.returncode != 0:
            print("错误：git commit 失败")
            return 1
        push = run(["git", *git_args(), "push", "origin", "master"], work)
        if push.returncode != 0:
            print("错误：git push 失败，请检查写入权限")
            return 1
        print(f"已同步 {len(files)} 个 Wiki 源文件：{names}")
        return 0
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
