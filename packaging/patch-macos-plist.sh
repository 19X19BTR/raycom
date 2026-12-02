#!/bin/bash
# 给已组装的 Raycom.app 补齐「本地网络」声明并重新签名。
# 缺 NSBonjourServices / NSLocalNetworkUsageDescription 时，DNS-SD 会直接返回
# NoAuth(-65555)，系统连授权弹窗都不会给。
set -euo pipefail
APP="${1:-/Applications/Raycom.app}"
DESC="Raycom 用于在局域网内发现并连接你的设备。"
SERVICE="_raycom._udp"

patch() {
  local plist="$1"
  [ -f "$plist" ] || return 0
  /usr/libexec/PlistBuddy -c "Set :NSLocalNetworkUsageDescription $DESC" "$plist" 2>/dev/null \
    || /usr/libexec/PlistBuddy -c "Add :NSLocalNetworkUsageDescription string $DESC" "$plist"
  /usr/libexec/PlistBuddy -c "Delete :NSBonjourServices" "$plist" 2>/dev/null || true
  /usr/libexec/PlistBuddy -c "Add :NSBonjourServices array" "$plist"
  /usr/libexec/PlistBuddy -c "Add :NSBonjourServices:0 string $SERVICE" "$plist"
  # 兼容旧版本对端（改名前广播的是 _oink._udp）
  /usr/libexec/PlistBuddy -c "Add :NSBonjourServices:1 string _oink._udp" "$plist" 2>/dev/null || true
}

patch "$APP/Contents/Info.plist"
patch "$APP/Contents/Helpers/Raycom.app/Contents/Info.plist"
find "$APP" -name "._*" -delete 2>/dev/null || true
bash "$(dirname "$0")/sign-macos.sh" "$APP"
