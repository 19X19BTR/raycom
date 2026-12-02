# Raycom = Oink 换壳（fork）改造说明

> 结论先说：要"功能完全一样"，唯一现实的做法是 **fork 官方源码换品牌**，不是重写。
> 重写版（`../oink-lite`）只是验证链路的技术原型，不在这个目标里。

## 一、来源与许可证（硬约束，别踩线）

- 上游：<https://github.com/oinkvm/oink>，版本 `0.3.7`
- 许可：**GPL-3.0-only** + [附加条款](LICENSE-ADDITIONAL-TERMS.md)
- 换品牌（改名 Raycom、换图标）在 GPL 下**是被允许的**，前提是：

| 义务 | 说明 | 本仓库怎么做 |
|---|---|---|
| 保留许可证 | 不删 `LICENSE`、`NOTICE`、`THIRD_PARTY_LICENSES.md`、`third-party-licenses.json` | 全部原样保留 |
| 保留作者署名 | 保留上游版权声明 | 全部原样保留 |
| 标注修改 | 说明"这是基于 Oink 的修改版，改了哪些" | 见本文件 + 发布页说明 |
| 分发仍用 GPL-3.0-only | 对外发 Raycom（含卖）时，必须提供完整源码，且仍是 GPL-3.0-only | 发布时同仓库给源码 |
| 不得用 Oink 名义推广 | 不能写"官方 Oink"、不能用它的名字宣传衍生品 | 对外只用 Raycom |

**只是自己用、不外发 → 上述分发义务不触发。** 但一旦发给别人（哪怕免费），就触发。

> 换句话说：Raycom 可以是你自己的软件，但它法律上是 GPL 的自由软件，别人拿到后也有权继续改、继续发。

## 二、改造分层（按可见度从外到内）

### P1 外壳（已完成）
- [x] `apps/oink/src-tauri/tauri.conf.json`：`productName` → `Raycom`，`identifier` → `com.raycom.desktop`，描述改中文
- [x] `apps/oink/src-tauri/Info.plist`：`CFBundleName` / `CFBundleDisplayName` → `Raycom`
- [x] 图标：`icons/icon.png` / `32x32.png` / `128x128.png` / `128x128@2x.png` / `icon.icns` / `icon.ico`（占位版，深底 + R + 三节点互联）
- [x] bundle id：`com.hachiwii.oink.ui` → **`com.raycom.desktop`**（打包后的 .app 里也改了）
- [ ] 应用版本号（现在是 `0.3.7`，要不要改 `1.0.0` 你定）

### P2 界面文案（已完成前端部分）

- [x] `apps/oink/src` 全量替换：**40 个文件、630 处** `Oink` → `Raycom`（含 en/ja/ko 语言包的中文源键，键和调用点同步改）
- [x] 前端重新构建、`oink` 主程序重新编译、装进 `Raycom.app` 并跑通
- [ ] Rust 侧的用户可见文案（菜单/通知/弹窗，139 个文件里有一部分）
- `apps/oink/src/i18n/messages/` 里 **355 处 `Oink`**，覆盖 en / zh-Hans / ja / ko 四种语言
- 另有 `apps/oink/src` 里 66 个文件出现品牌词（设置页、关于页、通知文案）
- 注意：**About 页里指向上游仓库的链接必须保留**（那是 GPL 署名义务，不是品牌）
- UI 组件来自 npm 包 `oink-ui@1.0.11`，它自带的少量文案改不了，除非也 fork 那个包

### P3 进程与系统集成（看不惯"活动监视器里还叫 oink"才需要）
- 二进制名：`oink-backend` / `oink-agent` / `oink-file-provider` / `oink-crash-collector`
- macOS：FinderSync 扩展名、FileProvider 域名、LaunchAgent plist、`ServiceManagement` 注册名
- Windows：服务名、MSI 升级码 / 产品码、防火墙规则名、凭据提供程序
- 内部 crate 名（`oink-input` 等 16 个）**建议不动**——用户看不见，改了纯风险

### P4 联网部分（必须处理，否则是给你自己的隐私挖坑）
- 遥测：走 **Sentry**（`crates/oink-telemetry`），DSN 由构建时注入 → 我们本地构建**没有 DSN 就不会上报**
- 更新：`crates/oink-update` + GitHub Releases；我们的构建**不带发布签名/清单，默认不会去拉官方更新**
- 建议：发布前把这两条在代码里彻底关掉，并把 About 里的赞助/官网链接改成你自己的

## 三、构建

```bash
# 前端
npm install --engine-strict=false     # 官方 pin 了 node 24.14.1/npm 11.11，本机 24.18 能跑，用这个绕过
npm run -w apps/oink build            # tsc + vite → apps/oink/dist

# 主程序（Tauri 壳 + 后端）
cargo build --release -p oink-ui      # 首次编译很慢（45 万行 Rust）
```

官方发布流程用 `build-support/package.py`（Python，管签名/公证/符号表/FileProvider 注册），
它需要 Apple Developer ID 和一堆私钥，我们**不跑它**，走 `tauri build` 出本地可用的 .app。

## 四、Windows 侧

- 这台 Mac 上交叉编译 Tauri 不现实（要 MSVC + WebView2）
- 但 `192.168.1.102` 那台已经能 SSH 进出（见 `../../memory/2026-12-01.md`），
  可以在它上面装 Rust + MSVC Build Tools 原生编译

## 五、当前进度（2026-12-01 18:25）

**已在 macOS 跑起来**：`/Applications/Raycom.app`

```
/Applications/Raycom.app
├── Contents/Info.plist            CFBundleName=Raycom, CFBundleIdentifier=com.raycom.desktop
├── Contents/MacOS/
│   ├── oink-backend      ← 我们自己编译的（38MB）
│   ├── oink-agent        ← 我们自己编译的（42MB）
│   ├── oink-crash-collector ← 我们自己编译的
│   └── oink-file-provider   ← 沿用官方 Swift 产物
├── Contents/Helpers/Oink.app  ← UI（我们自己编译的 oink 二进制 + 重写过的前端）
└── Contents/PlugIns/*.appex   ← 沿用官方 Swift 产物
```

验证：`oink-backend` 与 UI 都常驻，日志里 `product window shown`、`backend ready for UI`。
捆绑标识已改为 `com.raycom.desktop`，签名是 **ad-hoc**。

已知缺陷（都来自 ad-hoc 签名，不是代码问题）：
- File Provider（跨机拖拽）注册失败 `NSPOSIXErrorDomain code=4` → 拖拽不可用
- 与已安装的 Oink 共用 `~/Library/Application Support/Oink` 状态目录和 47470 端口 → **两者不能同时运行**
- 系统权限（辅助功能/输入监控）需要重新给 Raycom 授权，用正式签名后可避免反复

## 六、还没做

1. Rust 侧文案（menu bar 菜单、系统通知、错误弹窗）
2. 内部命名 P3（`oink-agent/backend`、`Oink.app` 助手名、`/Applications/Oink.app` 硬编码路径）——改动面大，需要同步改启动自检的 8 条路径
3. Windows 构建（在 192.168.1.102 上装 Rust + MSVC Build Tools 原生编译）
4. 正式签名（macOS Developer ID + 公证；Windows 代码签名证书）——不做的话只能自己用


## 七、Windows 构建（2026-12-01 20:05）

- 环境：Win11 + VS BuildTools(VCTools) + rustup 1.99 + cmake（机器 192.168.1.102）
- 源码：`C:\dev\raycom`（Mac 打包 tar 过去，前端 dist 一起带，Windows 不用 node）
- 编译：`cargo build --release -p oink-ui -p oink-agent -p oink-crash -p oink-winsvc --features oink-ui/custom-protocol`
  （需 vcvars64 + `CMAKE_GENERATOR=NMake Makefiles`）→ 成功 14m13s
- 产物：`C:\dev\dist\` 下 6 个 exe；已装到 `C:\Program Files\Raycom` 并注册服务 `Raycom`（LocalSystem）
- **未通**：UI 启动时后端准入校验 `input service identity verification failed`，需下一轮排查

## 八、Windows 服务准入修复（2026-12-01 20:35）

- 根因：Windows 服务名是连写的 `OinkInput`，不在 `\bOink\b` 的匹配范围里，未被替换；
  于是 Raycom 一直去校验本机已安装的 **Oink** 服务（`C:\Program Files\Oink\...`）→ 准入必然失败
- 修法：`OinkInput` → `RaycomInput`（17 个文件、41 处），服务按新名安装
- 结果：`oink_winsvc::platform::backend: RaycomInput launch server verified session=1`
- 遗留：日志每 0.5 秒刷 `update command rejected ... release trust is not configured`（未配置发布信任，功能无影响）

## 九、两端发现层验证（2026-12-01 21:00）

| 端 | mDNS 广播 | 监听 | TXT |
| --- | --- | --- | --- |
| Windows | `FiddlestickT (R7KS-6FAZ-ZCNT)` → `:47470` | TCP+UDP 47470, UDP 47471 | `os=windows gid=9dfd... id=c1e7...` |
| macOS | `TangRd (PR7R-5WBG-M6DW)` → `:47470` | 同上 | `os=macos gid=a1a1... id=b60f...` |

两端 gid 不同 = 不在同一分组，需在界面里配对。发现层本身已验证互通。
注意：macOS 端 backend 长时间运行后会停止 mDNS 广播，重启 App 恢复（上游行为，未改）。
