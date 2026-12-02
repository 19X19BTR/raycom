#!/bin/bash
# 把本地 Raycom 仓库推送到 GitHub，并（如已登录 gh）发布 Release。
#
# 用法：
#   ./push-to-github.sh git@github.com:19X19BTR/raycom.git
#   ./push-to-github.sh https://github.com/19X19BTR/raycom.git
#
# 前提：仓库已在 GitHub 网页上建好（空仓库，不要勾 README/LICENSE）。
set -euo pipefail
cd "$(dirname "$0")/.."

REPO_URL="${1:-}"
if [ -z "$REPO_URL" ]; then
  echo "用法: $0 <仓库地址>"
  echo "例:   $0 git@github.com:19X19BTR/raycom.git"
  exit 1
fi

echo "== 1/4 设置 remote =="
git remote remove origin 2>/dev/null || true
git remote add origin "$REPO_URL"
git remote -v

echo "== 2/4 推送 main =="
git push -u origin main

echo "== 3/4 打 tag v0.3.7 =="
git tag -f v0.3.7
git push -f origin v0.3.7

echo "== 4/4 发布 Release（需要 gh 已登录）=="
if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
  gh release create v0.3.7 \
    "dist/Raycom-macos-arm64.dmg" \
    "dist/Raycom-Setup-x64.exe" \
    "dist/SHA256SUMS.txt" \
    --title "Raycom 0.3.7（学习测试版，未签名）" \
    --notes-file docs/RELEASE_NOTES.md
  echo "Release 已创建。"
else
  echo "gh 未登录，跳过 Release。"
  echo "手动上传这三个文件即可："
  echo "  dist/Raycom-macos-arm64.dmg"
  echo "  dist/Raycom-Setup-x64.exe"
  echo "  dist/SHA256SUMS.txt"
fi

echo "完成。"
