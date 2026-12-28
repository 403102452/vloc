# VLoc · iOS 独立虚拟定位工具（Rust 核心）

> 轻量、无广告、免越狱、脱离电脑独立运行的 iOS 虚拟定位工具。  
> 基于 **Rust** 核心 + **SwiftUI** 原生界面，适配 **iOS 17.4 ~ iOS 27+**。

## 📦 直接下载（IPA 安装包）

- **最新版本直链下载**：👉 [**点击下载 VLoc.ipa**](https://github.com/FCharles-Wy/vloc/releases/latest/download/VLoc.ipa)（约 1.3 MB，arm64 未签名包）
- **全部历史版本**：[GitHub Releases](https://github.com/FCharles-Wy/vloc/releases)

---

## ✨ 核心特性

- **完全脱离电脑运行**：首次配对完成后，日常只需在手机上打开回环 VPN（LocalDevVPN）即可随时改定位，不再需要数据线或电脑。
- **纯净轻量无广告**：原生 SwiftUI + Rust 静态库（LTO 优化），整包仅约 **1.3 MB**，零广告、零追踪、完全开源。
- **适配最新 iOS 协议**：支持 iOS 17.4 ~ 27+ 的 **RPPairing（Remote Pairing）+ Bonjour 动态端口扫描 + TLS-PSK 安全隧道**。
- **中国区坐标自动纠偏**：内置高精度迭代法 **GCJ-02 → WGS-84** 纠偏（误差 < 1cm），在设置页可自由开关，解决中国大陆地图偏移数百米问题。
- **更稳的连接保活**：每 4 秒自动重发坐标保活、断线指数退避重连、连接超时保护（12s）与后台定位保活。
- **简洁好用的地图交互**：支持地图点选、关键词搜索地点、手动输入精确经纬度、一键启动/停止并恢复真实定位。

---

## 📱 普通用户安装与使用指南（无需 Xcode）

> **前提要求**：iPhone 系统版本 **iOS 17.0+**（推荐 17.4 / 18 / 26 / 27+），并已开启**开发者模式**（`设置 → 隐私与安全性 → 开发者模式`）。

### 第一步：安装 LocalDevVPN（App Store 免费）
在 iPhone 的 App Store 搜索并安装 **LocalDevVPN**。它只在手机内部创建一条本地回环隧道（`10.7.0.1`），不转发外部网络流量。

### 第二步：下载并侧载安装 `VLoc.ipa`（任选一种方式）

#### 方式 A：iLoader + SideStore（推荐，支持手机 7 天免电脑续签）
1. 在电脑（Mac / Windows / Linux）下载开源工具 [iLoader](https://iloader.app/)（仅约 18 MB，无需 Xcode）；
2. 用数据线连接 iPhone 并点击「信任」，在 iLoader 中登录免费 Apple ID：
   - 点击 **导入 IPA**，选择下载好的 **`VLoc.ipa`** 直接安装到手机；
   - 建议同时安装 **SideStore（稳定版）**，以后每 7 天只要开着 LocalDevVPN，在手机的 SideStore 中点一下刷新即可续签，彻底脱离电脑；
3. 装完后在手机打开 **`设置 → 通用 → VPN 与设备管理`**，信任你的开发者证书。

#### 方式 B：手机端已有自签工具 / 企业签
1. 手机 Safari 打开上方直链下载 `VLoc.ipa`（保存到「文件 → 下载项」）；
2. 在你常用的签名工具（SideStore / Feather / AltStore 等）中导入 `VLoc.ipa` 签名安装即可。

### 第三步：首次配对与开始使用
1. 打开 **LocalDevVPN**，点击 **Connect** 保持绿色 **`Connected`** 状态（测试时请先关闭其他代理 VPN，避免冲突）；
2. 打开手机上的 **「虚拟定位」** App：
   - 系统若弹出 **「查找并连接本地网络上的设备」**，务必点击 **允许**；
   - **关于 RPPairing 凭据**：
     - **iOS 27+**：直接选点并点击「开始虚拟定位」即可自动扫描本机端口并尝试本机配对；
     - **也可通过电脑一次性生成**：连上 USB 后使用本项目 `vloc-cli rppair rp_pairing.plist` 生成，或执行 `vloc-cli push-rppair` 直接写入 App 沙箱；
3. 在地图上点选目标地点（或顶部搜索地点 / 右下角手动输入经纬度），点击 **「开始虚拟定位」**；
4. 当状态栏变为绿灯 **「模拟定位生效中」** 后，切换至系统地图、高德地图或微信等应用即可看到定位已变更；点 **「停止」** 即可立刻恢复真实定位。

---

## ❓ 常见问题排查（FAQ）

| 现象 | 原因与解决办法 |
|---|---|
| 提示 **未扫描到 `_remotepairing._tcp` 端口** 或连不上 `10.7.0.1` | 1. 确认 **LocalDevVPN** 为绿色 `Connected`；<br>2. 确认没有开启小火箭等其他 VPN（iOS 同时只能开一个 VPN）；<br>3. 打开手机 `设置 → 隐私与安全性 → 本地网络`，确保「虚拟定位」开关已打开；<br>4. 保持手机 Wi‑Fi 处于打开状态。 |
| 提示 **开发者服务未就绪** | 重启手机后开发者磁盘镜像（DDI）会自动卸载。点右上角齿轮 → **3. 开发者镜像 DDI** 下载（约 20 MB），之后 App 会自动完成个性化挂载。 |
| 突然连不上 / 配对失效 | 修改锁屏密码、还原网络设置或系统大版本升级后，iOS 会重置配对密钥，重新配对或重新导入 `rp_pairing.plist` 即可。 |
| 定位偏移了几百米 | 点右上角齿轮，确认 **「中国区坐标纠偏 (GCJ-02 → WGS-84)」** 已开启；若在海外或直接输入 GPS 原始 WGS-84 坐标，可关闭此开关。 |
| 7 天后打不开 App | 免费 Apple ID 签名有效期为 7 天（最多同时 3 个侧载 App）。通过 SideStore 每周在手机上点一下刷新即可续签。 |

---

## 🛠️ 技术架构

```text
iPhone（完全脱离电脑）
 ├─ LocalDevVPN（回环 VPN）         10.7.0.1 ⇄ 本机系统服务
 └─ VLoc App（SwiftUI + Rust）
      ├─ SwiftUI 界面              地图点选 / 搜索 / 坐标编辑 / 设置 / 后台保活
      ├─ PortResolver.swift        Network.framework Bonjour 扫描 _remotepairing._tcp
      └─ libvloc_core.a（Rust）    C ABI (core/include/vloc.h)
           ├─ RPPairing 认证       RpPairingFile 校验 / 首次自动配对落盘
           ├─ TLS-PSK CDTunnel     建立加密隧道 + 用户态软件 TCP 栈 (jktcp)
           ├─ RSD & DDI 挂载       自动检查并按需通过 RSD 挂载个性化开发者镜像
           ├─ DVT 定位模拟         com.apple.instruments.server.services.LocationSimulation
           └─ 稳定性与纠偏         4s 保活重发 · 超时中断 · 指数退避重连 · GCJ-02→WGS-84
```

---

## 💻 开发者指南

### 目录结构

| 路径 | 说明 |
|---|---|
| `core/` | Rust 核心库（产出 `libvloc_core.a`）与桌面命令行工具 `vloc-cli` |
| `core/include/vloc.h` | 暴露给 Swift 的 C ABI 头文件 |
| `ios/` | SwiftUI 工程源码及 XcodeGen 配置 `project.yml` |
| `scripts/build-rust-ios.sh` | 交叉编译 `aarch64-apple-ios` 静态库脚本 |
| `.github/workflows/build-ipa.yml` | GitHub Actions 零本地 Xcode 自动编译与 Release 发布流程 |

### 零本地 Xcode 云端打包与发版

- **推送到 `main` 分支**：GitHub Actions 在 `macos-15` 上自动编译 Rust 核心与 SwiftUI，并上传 `VLoc.ipa` 构建产物；
- **发布正式下载链接**：打一个版本标签并推送，CI 会自动编译并创建可公开直链下载的 GitHub Release：
  ```bash
  git tag v0.1.1
  git push origin v0.1.1
  ```

### Mac 命令行工具 `vloc-cli`

```bash
cd core && cargo build --release

# 1. 通过 USB 生成 iOS 17.4~27+ RPPairing 凭据
./target/release/vloc-cli rppair rp_pairing.plist

# 2. 通过 USB 生成并直接写入手机“虚拟定位”App 沙箱（无需手动传文件）
./target/release/vloc-cli push-rppair

# 3. 直接在 Mac 上通过 USB 测试修改定位（--gcj 自动纠偏）
./target/release/vloc-cli set 39.908722 116.397499 --gcj

# 4. 清除模拟定位
./target/release/vloc-cli clear
```

---

## 🙏 致谢与许可

- 核心通信协议层基于开源项目 [jkcoxson/idevice](https://github.com/jkcoxson/idevice)（MIT License）。
- 本项目采用 **MIT License** 开源，详见 [LICENSE](LICENSE)。

> [!NOTE]
> **合规与免责声明**：本工具基于 Apple 官方提供的开发者定位模拟调试接口实现，仅供 iOS 应用开发调试、地理围栏测试与个人学习研究使用。请勿将其用于违反平台服务条款或法律法规的用途，因不当使用产生的任何后果由使用者自行承担。
