# Raycom

**一套键鼠，操控多台电脑。剪贴板与文件在设备之间直接对传。**

所有流量都在局域网内点对点直连，不经过任何服务器，不上传任何数据。

> ### 关于来源
>
> Raycom 是 [Oink](https://github.com/oinkvm/oink)（作者 Haowei Cao / hachiwii）的**修改版**，按 GPL-3.0-only 发布。
>
> **核心功能由上游作者实现**：跨设备键鼠控制、剪贴板同步、文件点对点传输、mDNS 发现、配对协议。
>
> **本仓库做的是品牌化与工程化改造**：产品命名、Bundle 标识、可执行文件名、图标重绘、四语言文案替换、打包与构建流程调整。
>
> 逐项改动见 [MODIFICATIONS.md](MODIFICATIONS.md)，不列在其中的即与上游一致。

---

## 它能做什么

| 能力 | 状态 |
|---|---|
| 一套键鼠控制多台电脑（鼠标跨屏边缘切换） | ✅ |
| 剪贴板文字同步 | ✅ |
| 剪贴板文件同步（这边复制，那边粘贴） | ✅ |
| 设备自动发现（mDNS）+ 6 位码配对 | ✅ |
| 局域网直连，实测延迟 4–6 ms | ✅ |
| 多屏布局保存与切换 | ✅ |
| 手机 → 电脑传文件（安卓 / iPhone，免装 App） | 🚧 开发中 |
| 拖拽到 Finder / 资源管理器（File Provider） | ⚠️ 需要 Apple Developer ID，当前版本不可用 |
| 跨网络（异地）连接 | ⚠️ 未启用中继 |
| 自动更新 | ⚠️ 无更新服务器 |

## 适用系统

- **macOS**：14.2 及以上，Apple 芯片（arm64）
- **Windows**：10 / 11，64 位

## 安装

### macOS

1. 下载 `Raycom-macos-arm64.dmg`，打开，把 Raycom 拖进「应用程序」。
2. 第一次打开会被 Gatekeeper 拦下（**当前版本没有 Apple 开发者签名**，系统提示是真的）。
3. 右键点 Raycom →「打开」→ 再点「打开」。之后正常双击即可。
4. **必须授予两个权限**：辅助功能、输入监控。授权后如果功能仍不生效，点软件里的「重启 Raycom 以生效」——macOS 只把新授权交给新进程。

### Windows

1. 运行 `Raycom-Setup-x64.exe`。
2. SmartScreen 会提示「已保护你的电脑」，点「更多信息」→「仍要运行」。
3. 安装完成后服务 `RaycomInput` 会自动注册并启动。

## 配对

两台设备装好后，在任一台上点「添加设备」，另一台会显示 6 位配对码，输入即完成。

## 支持 Raycom

Raycom 免费、无广告、无订阅、不上传任何数据。

需要说清楚的是：**Raycom 不是从零开发的**。核心功能来自上游 Oink，本仓库做的是品牌化与工程化改造——把一套已有的代码库改成能自己发布、自己打包、自己维护的状态。

如果它对你有用，可以扫码随意打赏——款项用于服务器、签名证书与后续开发。

<img src="docs/support-qr.jpg" alt="微信赞赏码" width="260">

## 从源码构建

```bash
# 依赖：Rust（stable）、Node.js 24+、pnpm
pnpm install
pnpm --filter oink-ui build
cargo build --release -p oink-ui -p oink-agent -p oink-crash
```

macOS 打包脚本见 `packaging/`，Windows 安装脚本见 `dist/`。

## 许可与出处

Raycom 基于 [Oink](https://github.com/oinkvm/oink)（作者 Haowei Cao / hachiwii）修改而来，
按 **GPL-3.0-only** 发布，保留原作者版权与全部许可文件。

- 许可：[`LICENSE`](LICENSE)、[`LICENSE-ADDITIONAL-TERMS.md`](LICENSE-ADDITIONAL-TERMS.md)
- 第三方许可：[`NOTICE`](NOTICE)、[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)
- 本仓库相对上游的改动：[`MODIFICATIONS.md`](MODIFICATIONS.md)

© 2026 Raycom
