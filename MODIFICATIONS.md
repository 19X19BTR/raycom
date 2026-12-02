# 修改声明（GPL-3.0-only 第 5 条要求）

本仓库是 **Raycom**，是 [Oink](https://github.com/oinkvm/oink)（作者 Haowei Cao / hachiwii，上游版本 0.3.7，本版本 1.0.0）的**修改版**。

- 上游源码：<https://github.com/oinkvm/oink>
- 上游许可：**GPL-3.0-only** + 附加条款（见 `LICENSE`、`LICENSE-ADDITIONAL-TERMS.md`）
- 本修改版同样以 **GPL-3.0-only** 发布，保留上游全部版权声明与许可文件
- 修改目的：**学习与测试**（换壳/品牌化的工程实践），不用于商业分发

## 相对上游的修改（2026-12-01 ~ 2026-12-02）

### 1. 品牌

| 项目 | 上游 | 本仓库 |
|---|---|---|
| 产品名 | Oink | Raycom |
| macOS bundle 标识 | `com.hachiwii.oink` | `com.raycom.desktop` |
| 辅助进程标识 | `com.hachiwii.oink.ui` | `com.raycom.desktop.ui` |
| 扩展标识 | `com.hachiwii.oink.{fileprovider,findersync,paste}` | `com.raycom.desktop.{...}` |
| 数据目录 | `~/Library/Application Support/Oink` | `~/Library/Application Support/Raycom` |
| 日志目录 | `~/Library/Logs/Oink` | `~/Library/Logs/Raycom` |
| 缓存目录 | `~/Library/Caches/com.hachiwii.oink` | `~/Library/Caches/com.raycom.desktop` |
| Windows 数据目录 | `%LOCALAPPDATA%\Oink` | `%LOCALAPPDATA%\Raycom` |
| 图标 | Oink 猪鼻 | 三节点标记（`apps/oink/src-tauri/icons/*` 重新绘制） |

界面文案：`apps/oink/src` 内 `Oink` → `Raycom`（含中/英/日/韩语言包）。
Rust 源码中用户可见字符串同步替换；4 字节 Carbon 热键签名由 `Oink` 改为 `Rayc`。

### 2. 可执行文件与打包路径

| 上游 | 本仓库 |
|---|---|
| `oink-backend` | `raycom-backend` |
| `oink-agent` | `raycom-agent` |
| `oink-service`（Windows 服务） | `raycom-service`（服务名 `RaycomInput`） |
| `oink-crash-collector` | `raycom-crash-collector` |
| `oink-update-worker` | `raycom-update-worker` |
| `oink-file-provider` | `raycom-file-provider` |
| `oink`（UI 可执行） | `Raycom` |
| `Oink.app`（helper） | `Raycom.app` |
| `OinkPaste.app` / `OinkFileProvider.appex` / `OinkFinderSync.appex` | `RaycomPaste.app` / `RaycomFileProvider.appex` / `RaycomFinderSync.appex` |

`NSBonjourServices` 同时声明 `_raycom._udp` 与 `_oink._udp`；当前广播使用 `_oink._udp`
（原因：mDNSResponder 对服务类型声明的判定按 bundle id 缓存，改声明需重登录才生效，
为兼容先行保留上游服务名；熟悉后可切回）。

### 3. 移除的上游功能（因无对应服务端，保留即为误导）

| 功能 | 处理 |
|---|---|
| 标题栏「赞助」入口（作者微信赞赏码 / Ko-fi） | 整块删除 |
| 标题栏「更新」胶囊 + 更新弹窗 | 不渲染（无在线更新通道） |
| 包内更新说明（上游 Release Notes） | 替换为 Raycom 自己的说明 |
| 设置项「自动检查更新」「更新频道」「检查更新」 | 删除 |
| 设置项「上报崩溃记录和性能数据」+ 空隐私政策链接 | 删除（二进制的遥测端点为编译期注入，本版本未注入，等于不存在） |
| 关于页的上游 GitHub 按钮、作者版权行 | 删除 / 改为 © 2026 Raycom |

### 4. 构建与签名

- 新增 `packaging/make-macos-cert.sh`：生成自签名代码签名证书（仅本地钥匙串）
- 新增 `packaging/sign-macos.sh`：用固定证书签名，使 TCC（辅助功能/输入监控）授权跨构建有效
- 新增 `packaging/patch-macos-plist.sh`：补齐 `NSBonjourServices` / `NSLocalNetworkUsageDescription`
- 新增 `dist/win-install.ps1` / `win-uninstall.ps1` / `dist/nsis/raycom.nsi`：Windows 安装程序

### 5. 未修改

- 核心协议、加密、配对算法、输入注入、剪贴板与文件传输逻辑
- 上游 `LICENSE`、`LICENSE-ADDITIONAL-TERMS.md`、`NOTICE`、`THIRD_PARTY_LICENSES.md`

## 分发注意

若对外分发 Raycom，必须同时提供**完整对应源码**（本仓库即可），并保留上述许可与声明文件。
本版本**未经任何代码签名与公证**，使用者需自行绕过系统拦截；分发者应明确告知这一点。
