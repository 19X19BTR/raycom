#!/bin/bash
# 用固定的自签名证书签 Raycom，保证 TCC（辅助功能/输入监控）授权跨构建有效。
# 原理：ad-hoc 签名会让 TCC 把授权绑到 cdhash，每次重编哈希变化 → 授权失效；
#       证书签名让 TCC 绑到 "identifier + certificate root"，重建后依然匹配。
set -euo pipefail
APP="${1:-/Applications/Raycom.app}"
IDENTITY="${RAYCOM_SIGN_IDENTITY:-Raycom Development}"

if ! security find-identity -v -p codesigning | grep -q "$IDENTITY"; then
  echo "缺少签名证书：$IDENTITY"
  echo "先执行 packaging/make-macos-cert.sh 生成一次（仅需一次）"
  exit 1
fi

codesign --force --deep --sign "$IDENTITY" --timestamp=none "$APP"
codesign --verify --deep --strict "$APP"
codesign -d -r- "$APP" 2>&1 | tail -1
echo "已用 '$IDENTITY' 签名：$APP"
