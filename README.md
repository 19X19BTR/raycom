# Raycom

> ## ⚠️ 重要声明（请先读完）
>
> - **本软件没有任何代码签名证书**。macOS 与 Windows 都**不会**认为它是可信程序。
> - **仅供学习与测试使用**，不提供任何担保，不承诺数据安全，请勿用于生产环境或重要数据。
> - 安装时**必须手动绕过系统的安全拦截**（下面有具体步骤）。系统弹的警告是真的，绕过与否由你自行判断并承担后果。
> - 这是 [Oink](https://github.com/oinkvm/oink)（作者 Haowei Cao / hachiwii，GPL-3.0-only）的**修改版**，
>   按 GPL-3.0 保留原作者版权与许可，修改范围见 [`MODIFICATIONS.md`](MODIFICATIONS.md)。

Raycom 让局域网内的多台 Mac / Windows 电脑共用一套键盘鼠标，并在它们之间同步剪贴板与文件。
所有流量都在局域网内点对点直连，**不经过任何服务器，也不上传任何数据**。

## 它能做什么

| 功能 | 状态 |
|---|---|
| 一套键鼠控制多台电脑（鼠标跨屏边缘切换） | ✅ |
| 剪贴板文字同步 | ✅ |
| 剪贴板文件同步（复制文件 → 另一台粘贴） | ✅ |
| 设备自动发现（mDNS）+ 6 位码配对 | ✅ |
| 同一局域网内直连，低延迟（实测 4–6ms） | ✅ |
| 拖拽文件到 Finder / 资源管理器 | ❌ 需要 Apple Developer ID（App Group），本版本不可用 |
| 跨网络（不同地点）连接 | ❌ 未启用中继 |
| 自动更新 | ❌ 无更新服务器 |
| 崩溃上报 | ❌ 无上报端点（代码里也没有） |

## 安装：macOS

要求：**macOS 14.2 及以上**，Apple 芯片（arm64）。

1. 打开 `Raycom-macos-arm64.dmg`，把 `Raycom.app` 拖进 `应用程序`
2. **第一次打开会被系统拦截**（"无法打开，因为 Apple 无法验证…"）。放行方式二选一：
   - 在 Finder 里**右键 → 打开 → 仍要打开**
   - 或：系统设置 → 隐私与安全性 → 页面底部找到被拦的条目 → **仍要打开**
3. 打开后按引导到"权限"页，去 **系统设置 → 隐私与安全性**：
   - **辅助功能** → 打开 Raycom
   - **输入监控** → 打开 Raycom
4. 回到 Raycom，点 **「重启 Raycom 以生效」**（macOS 只把新授权交给新进程）
5. 与另一台设备配对（见下）

> 提示：因为签名是本地自签证书，**每次重新安装都需要重新授权一次**。这是系统机制，不是软件缺陷。

## 安装：Windows

要求：Windows 10 1809+ 或 Windows 11（x64），需要 **WebView2 Runtime**（Win10 LTSC 需先装）。

1. 双击 `Raycom-Setup-x64.exe`
2. **SmartScreen 会拦截**（"Windows 已保护你的电脑"）→ 点 **更多信息 → 仍要运行**
3. UAC 会提示"未知发布者" → 允许（安装需要管理员权限，因为要注册后台服务）
4. 安装程序会自动：装到 `C:\Program Files\Raycom`、注册服务 `RaycomInput`、放行防火墙端口、创建登录启动项
5. 与另一台设备配对

卸载：设置 → 应用 → Raycom → 卸载（或运行安装目录下的 `Uninstall.exe`）。

## 配对

1. 两台设备连**同一个局域网**（同一路由器 / 同一 Wi-Fi）
2. 在任一台点"添加设备"，选择对方的设备名
3. 屏幕上出现 **6 位数字**，在另一台输入或核对一致
4. 完成后两台会互相出现在设备列表里，右下角显示延迟

## 已知限制

- **未签名**：每次安装都要手动放行；部分杀毒软件可能误报
- **拖拽到 Finder / 资源管理器不可用**：该功能依赖 Apple 的 App Group 权限，需要付费开发者账号
- **仅限局域网**：两台设备必须能互相看见（同一网段）；跨地点需要额外的中继服务器，本版本没有
- **不保证兼容上游**：Raycom 与 Oink 的发现协议服务名一致（`_oink._udp`），但数据格式如有差异不保证互通

## 从源码构建

```bash
# 依赖：Rust（cargo）、Node.js 20+、macOS 需要 Xcode Command Line Tools
npm install --workspace apps/oink
npm run -w apps/oink build
cargo build --release -p oink-ui -p oink-agent -p oink-crash --features oink-ui/custom-protocol

# macOS 签名（自签名证书，一次性生成）
./packaging/make-macos-cert.sh
./packaging/sign-macos.sh /Applications/Raycom.app
```

Windows 构建需要 Visual Studio Build Tools + CMake，详见上游文档。

## 许可

- 本仓库是 **GPL-3.0-only** 的修改版，保留上游 `LICENSE`、`NOTICE`、`THIRD_PARTY_LICENSES.md`
- 修改内容与日期见 [`MODIFICATIONS.md`](MODIFICATIONS.md)
- 上游项目：<https://github.com/oinkvm/oink>
- **无任何担保**：见 GPL-3.0 第 15、16 条
