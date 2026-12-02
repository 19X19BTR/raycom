# Raycom 安装包（自建构建，非官方发布）

## macOS (arm64)
1. 解压 Raycom-macos-arm64.zip，把 Raycom.app 拖进 /Applications
2. 首次打开：右键 → 打开（ad-hoc 签名，Gatekeeper 会拦一次）
3. 系统设置 → 隐私与安全性：
   - 辅助功能 → 勾上 Raycom（注入键鼠必需）
   - 输入监控 → 勾上 Raycom（抓键鼠必需）
4. 重启 Raycom

已知限制：跨设备拖拽不可用（ad-hoc 签名缺 App Group entitlement，需要 Developer ID 才能修）

## Windows (x64)
1. 解压 Raycom-windows-x64.zip 到 C:\Program Files\Raycom
2. 管理员 PowerShell：
   icacls "C:\Program Files\Raycom" /inheritance:r /grant "SYSTEM:(OI)(CI)F" /grant "Administrators:(OI)(CI)F" /grant "Users:(OI)(CI)RX"
   New-Service -Name RaycomInput -BinaryPathName '"C:\Program Files\Raycom\oink-service.exe"' -StartupType Automatic
   Start-Service RaycomInput
3. 运行 C:\Program Files\Raycom\oink.exe

## 配对
两端都跑起来后，任一端打开主窗口 → 完成首次引导 → 选对方设备 → 输入 6 位配对码。
两台机器的 mDNS 广播已验证互通（`_oink._udp`，端口 47470）。

## 许可
GPL-3.0-only（含附加条款）。本包基于 Oink 0.3.7 修改，修改内容见 ../MODIFICATIONS.md。
分发本包必须同时提供完整源码并保留原作者署名。
