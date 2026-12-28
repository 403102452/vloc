# vloc · iOS 手机端独立虚拟定位（SwiftUI + Rust 核心）

基于 **LocalDevVPN 本地回环隧道（`10.7.0.1`）+ Bonjour 动态端口发现 + RPPairing 安全配对 + Apple DVT `LocationSimulation` 开发者服务** 实现的 iOS 手机端独立虚拟定位工具。

**无需越狱，无需常连电脑，也无需在本地安装 Xcode**。首次完成配对与镜像准备后，即可在 iPhone 上随时随地独立修改系统级全局 GPS 定位（支持 iOS 17.4 ~ iOS 27+）。

---

## 核心特性

- **手机端完全独立运行（iOS 17.4 ~ 27+）**：采用新一代 `_remotepairing._tcp` Bonjour 服务发现 + `RemotePairingClient` + `TLS-PSK CDTunnel` 用户态 TCP/IP 隧道协议栈，直连本机 `remotepairingd` 与 `RSD` 服务。
- **现成 IPA 开箱即用**：[GitHub Releases](https://github.com/FCharles-Wy/vloc/releases/latest) 直接提供编译好的未签名安装包 [**`VLoc.ipa`**](https://github.com/FCharles-Wy/vloc/releases/latest/download/VLoc.ipa)（arm64，约 1.3 MB），并内置本地回环配置文件 [`vpn/loopback.yaml`](vpn/loopback.yaml)，配合任意自签工具即可安装使用。
- **Mac CLI 一键写沙箱**：配套 `vloc-cli push-rppair` 命令，USB 连接一次即可自动识别自签后的 App Bundle ID，生成 `rp_pairing.plist` 并直接写入手机 App 沙箱，省去手动传文件步骤。
- **App 内置 DDI 下载与自动挂载**：支持在设置页一键下载 Personalized DDI 开发者磁盘镜像（约 20 MB），手机重启后通过 RSD 安全隧道自动向 Apple TSS 请求个性化签名并挂载。
- **中国区地图厘米级纠偏**：内置 `GCJ-02 ⇄ WGS-84` 30 轮迭代反解算法（精度 `< 1e-7°`，约 1 cm），解决中国大陆地图选点直接注入 GPS 偏移数百米的问题。
- **稳态保活与秒级恢复**：4 秒周期重发坐标兼作连接心跳，配合 `CLLocationManager` 低功耗后台驻留防止系统挂起；单步握手带独立超时与即时取消，异常断线按 `1s → 2s → 4s → 8s` 指数退避自动重连；点击停止或断开连接立即恢复真实 GPS 定位。

---

## 快速安装与使用（免 Xcode）

### 1. 下载并安装 `VLoc.ipa`

- **一键直链下载（免登录 GitHub）**：👉 [**点击下载最新版 VLoc.ipa（Releases）**](https://github.com/FCharles-Wy/vloc/releases/latest/download/VLoc.ipa) ｜ 历史归档见 [Releases](https://github.com/FCharles-Wy/vloc/releases)（仓库亦保留基础包 [`dist/VLoc.ipa`](dist/VLoc.ipa)）
- **免电脑自动更新源（SideStore / AltStore / Feather / ESign）**：
  ```text
  https://raw.githubusercontent.com/FCharles-Wy/vloc/main/source.json
  ```
- **应用信息**：显示名称 `虚拟定位` · 默认 Bundle ID `com.vloc.app` · 最新版本 `0.1.2 (3)` · 架构 `arm64` · 最低系统 `iOS 17.0`

**签名安装方式（任选其一）**：
- **手机端已有签名工具**（如 **SideStore** / **Feather** / **AltStore** / **TrollStore** / 各类自签工具）：将 `VLoc.ipa` 发送到手机，直接导入签名安装即可（免费 Apple ID 使用 SideStore 每 7 天可在手机端一键无线续签）。
- **首次引导安装 SideStore**：可在 Mac 上通过 **iLoader**（`iloader.app`）安装 SideStore 到手机，再在 SideStore 中导入 `VLoc.ipa`。

### 2. 手机系统与回环 VPN 准备

1. **开启开发者模式**：进入 iPhone `设置 → 隐私与安全性 → 开发者模式`，开启后按提示重启并点击确认。
2. **准备本地回环 VPN（二选一，均仅回环本机 `10.7.0.1`，不走外网代理）**：
   > **为什么不直接提供 VPN 的 IPA？** VPN 依赖 Apple 的 `NetworkExtension` 权限，免费 Apple ID 无法侧载签名，因此需通过 App Store 官方免费应用加载回环配置（永不过期、不占 3 个侧载名额）。
   - **新用户推荐 — App Store 免费安装 [Clash Mi](https://apps.apple.com/app/clash-mi/id6744321968) + 导入本仓库回环配置**：
     1. 在 App Store 免费下载 **Clash Mi**；
     2. 打开 Clash Mi → **核心覆写 → TUN** → **关闭「覆写」**（设为不覆写，否则 Clash Mi 默认覆写会抹掉回环配置中的 `loopback-address: 10.7.0.1`）；
     3. 进入 Clash Mi 配置页 → 导入配置 → 粘贴本仓库直链（已导入过的旧用户点击配置卡片上的 **更新** 即可拉取最新配置）：
        ```text
        https://raw.githubusercontent.com/FCharles-Wy/vloc/main/vpn/loopback.yaml
        ```
     4. 选中 `loopback.yaml` 并打开连接开关（允许添加 VPN 配置）；同时**保持手机 Wi-Fi 开启**。
   - **老用户已有 LocalDevVPN**：此前已下载过 **LocalDevVPN**（现已从 App Store 下架）的用户，直接打开保持 `Connected` 即可，无需再装 Clash Mi。
3. **授予必要权限**：首次打开「虚拟定位」时：
   - 允许 **本地网络（Local Network）** 权限（必需，用于发现本机 `_remotepairing._tcp` 端口及访问 `10.7.0.1`）；
   - 允许 **位置（始终）** 权限（仅用于后台保活以维持 DVT 隧道不断开，不采集或上传任何位置信息）。

### 3. 配置 `RPPairing` 配对凭据（仅需一次）

提供三种配对方式，任选其一：

#### 方式 A：Mac 数据线一键生成并直写手机 App 沙箱（推荐）
将已安装好「虚拟定位」的 iPhone 用数据线连接 Mac（在手机上点击“信任此电脑”），在仓库根目录执行：

```bash
cd core && cargo build --release
./target/release/vloc-cli push-rppair
```

- 工具会自动扫描手机中已安装的「虚拟定位」App（即使自签工具修改了 Bundle ID 后缀也能自动识别；也可显式指定 `./target/release/vloc-cli push-rppair <你的bundle_id>`）。
- 手机弹出“信任”或锁屏密码确认时点击允许，工具会通过 `HouseArrest + AFC` 直接把 `rp_pairing.plist` 写入 App 沙箱 `/Library/Application Support/rp_pairing.plist`，无需手动导入。

#### 方式 B：导出配对文件后通过 AirDrop /“文件”导入
```bash
cd core && cargo build --release
./target/release/vloc-cli rppair ~/Desktop/rp_pairing.plist
```
将生成的 `rp_pairing.plist` 通过 AirDrop 发到手机，直接选择用 **「虚拟定位」** 打开，或在 App 右上角 **「设置 → 1. RPPairing 凭据 → 导入 RPPairing 文件」** 中选择该文件。

#### 方式 C：手机本机直连首次配对
在支持本机回环首次配对的系统环境（如 iOS 27）下，确保 `LocalDevVPN` 已连接后，直接返回主界面点击 **「开始虚拟定位」**，引擎会自动发起本机 `RPPairing` 配对并将凭据持久化至沙箱。

### 4. 下载开发者磁盘镜像（DDI）与日常使用

1. **下载 DDI（首次）**：打开 App 右上角 **「设置 → 3. 开发者镜像 DDI」**，点击 **「下载（约 20MB）」**，App 会自动拉取 `Image.dmg`、`Image.dmg.trustcache` 和 `BuildManifest.plist`。
   > 手机重启后系统会卸载开发者镜像；每次启动模拟时，若检测到尚未挂载，App 会自动通过安全隧道连接 Apple TSS 完成个性化签名并挂载（首次挂载需联网；若其它工具已挂载则自动跳过）。
2. **日常使用（完全脱离电脑）**：
   - 打开 **LocalDevVPN** 保持 `Connected`；
   - 打开 **虚拟定位**：可在地图直接点击选点、顶部搜索栏搜索地址/POI，或点控制卡片右上角铅笔按钮手动输入精确经纬度；
   - 点击 **「开始虚拟定位」** 即可全局生效；生效期间随时选新位置点 **「移动到此处」** 即可实时切换位置；
   - 点击 **「停止」** 立即清除模拟并恢复真实 GPS 定位。

### 5. 手机端免电脑无线更新与自动推送

已安装过本应用的手机**后续升级完全不需要连接电脑**，只要使用相同签名工具直接覆盖安装，**沙箱内的 `rp_pairing.plist` 配对凭据与已下载的 `DDI` 镜像会自动完整保留**：

- **方式一：App 端内自动检测 + 一键唤起更新（v0.1.2+ 内置）**
  App 启动时会自动检测新版本并在地图顶部弹出「发现新版本」横幅，点击 **「一键更新」** 即可直接唤起手机上的 **SideStore / Feather / AltStore** 自动拉取新版 `VLoc.ipa` 完成重签覆盖升级。
- **方式二：订阅软件源自动接收更新推送（推荐）**
  在手机上的 **SideStore / Feather / AltStore / ESign**「软件源（Sources）」中添加本仓库源链接（或在 App `设置 → 6. 免电脑无线更新` 中点击一键添加）：
  ```text
  https://raw.githubusercontent.com/FCharles-Wy/vloc/main/source.json
  ```
  每次仓库发布新版本 Tag 时，GitHub Actions 会自动构建 IPA 并更新 `source.json`，你的签名器会自动显示更新红点，点一下「Update」即可升级。
- **附：Clash Mi 回环配置更新**
  若后续 `vpn/loopback.yaml` 有优化，无需重装 App，直接在 Clash Mi 配置卡片上点击 **「更新」** 即可同步。

---

## 系统架构与协议链路

```text
iPhone (iOS 17.4 ~ 27+ 手机端独立模式)
 ├─ LocalDevVPN (App Store)          建立本地回环网卡 10.7.0.1 → 路由至手机自身守护进程
 └─ 虚拟定位 App (VLoc)
      ├─ SwiftUI 层
      │   ├─ ContentView / SettingsView   MapKit 选点 · POI 搜索 · 经纬度编辑 · 5 步设置引导
      │   ├─ PortResolver (NWBrowser)     0/5 Bonjour 扫描 _remotepairing._tcp 动态候选端口
      │   └─ Engine (@MainActor)          0.6s FFI 状态轮询 · DDI 在线下载 · CLLocationManager 后台保活
      │
      └─ Rust 核心静态库 (libvloc_core.a, C ABI)
          ├─ coord.rs                     GCJ-02 → WGS-84 30 轮迭代纠偏 (< 1e-7° / ~1cm)
          └─ session.rs (Tokio 异步状态机 + 单步超时/即时取消 + 1s~8s 指数退避重连)
              ├─ 1/5 TCP 连接              遍历候选端口连接 10.7.0.1:<port> (remotepairingd)
              ├─ 2/5 RPPairing 认证        RpPairingSocket + RemotePairingClient 握手并持久化凭据
              ├─ 3/5 TLS-PSK 安全隧道      create_tcp_listener → connect_tls_psk_tunnel_native (CDTunnel)
              │                           └─ 用户态 TCP/IP 协议栈 Adapter (按隧道 MTU 动态协商 MSS)
              ├─ 4/5 RSD 握手与 DDI 挂载   RsdHandshake → ImageMounter 按需读取 UniqueChipID 个性化挂载
              └─ 5/5 DVT 定位注入与保活    RemoteServerClient → LocationSimulationClient (每 4s 保活重发)
```

此外，Rust 核心还内置了第二条传输通道 **`Transport::Lockdown`**（供 Mac 端 `vloc-cli` 通过 USB `usbmuxd` 或传统 `Lockdown` 配对文件调试验证）：
`HeartbeatClient (Marco/Polo 心跳) → ImageMounter 挂载 DDI → CoreDeviceProxy 软件隧道 → RSD → DVT LocationSimulation`。

---

## 仓库目录与源码模块说明

```text
vloc/
├── dist/
│   └── VLoc.ipa                       # 预编译好的 iOS 真机未签名安装包 (arm64)
├── vpn/
│   └── loopback.yaml                  # 供 App Store 免费软件 Clash Mi 导入的 10.7.0.1 本地回环配置
├── core/                              # Rust 核心库 (vloc_core) 与 Mac 命令行工具 (vloc-cli)
│   ├── Cargo.toml                     # Rust 2024 配置，编译 staticlib/rlib 与 CLI，Release 体积优化 (opt-level="z", LTO)
│   ├── Cargo.lock                     # 依赖版本锁（基于 jkcoxson/idevice、tokio、ring、plist、serde）
│   ├── include/
│   │   └── vloc.h                     # 暴露给 Swift 的 C ABI 接口头文件
│   └── src/
│       ├── lib.rs                     # 全局线程安全引擎单例管理与全部 extern "C" FFI 导出实现
│       ├── session.rs                 # 双通道定位会话状态机（RPPairing + Lockdown）、DDI 挂载、4s 保活、超时取消与错误诊断
│       ├── coord.rs                   # 中国区 GCJ-02 ⇄ WGS-84 坐标转换算法及单元测试
│       └── bin/
│           └── vloc-cli.rs            # Mac 端 CLI：RPPairing 生成、HouseArrest/AFC 直推沙箱、USB 模拟/清除定位
├── ios/                               # iOS 原生 SwiftUI 客户端工程 (iOS 17.0+)
│   ├── project.yml                    # XcodeGen 工程配置（自动执行 Rust 预构建脚本、链接 libvloc_core.a、配置权限）
│   ├── VLoc.xcodeproj/                # 由 XcodeGen 生成的 Xcode 工程文件
│   └── VLoc/
│       ├── VLocApp.swift              # App 入口，挂载全局 Engine 并支持 onOpenURL 直接导入 .plist 配对文件
│       ├── VLoc-Bridging-Header.h     # Swift 桥接头文件（引入 vloc.h）
│       ├── Info.plist                 # Bonjour (_remotepairing._tcp)、本地网络、后台定位保活与文档打开类型声明
│       ├── PortResolver.swift         # 基于 Network.NWBrowser 的本机 _remotepairing._tcp 动态端口扫描器
│       ├── Engine.swift               # Swift ⇄ Rust 桥接、配对文件校验、DDI 下载、状态轮询与后台定位保活
│       ├── ContentView.swift          # MapKit 地图主界面、地点搜索、经纬度编辑卡片、状态指示灯与脉冲标注
│       └── SettingsView.swift         # 设置页（RPPairing 导入、回环 IP/端口配置、DDI 下载、GCJ-02 纠偏开关）
├── scripts/
│   └── build-rust-ios.sh              # 编译 iOS 真机 (aarch64-apple-ios) / 模拟器静态库到 build/ios/libvloc_core.a
├── .github/
│   └── workflows/
│       └── build-ipa.yml              # GitHub Actions 云端自动构建未签名 VLoc.ipa 与发布 Release 工作流
└── LICENSE                            # MIT 开源许可证
```

---

## C ABI 接口说明（`core/include/vloc.h`）

Swift 层通过 Bridging Header 直接调用 `libvloc_core.a` 导出的 C 函数：

| 函数签名 | 说明 | 返回值 |
|---|---|---|
| `int32_t vloc_start_rp(const char *pairing_path, const char *host, const char *ports_csv, const char *ddi_dir)` | 启动 iOS 17.4~27+ `RPPairing` 引擎；`host` 为 `NULL` 时默认 `"10.7.0.1"`，`ports_csv` 为逗号分隔候选端口，`ddi_dir` 可为 `NULL` | `0` 成功，`-1` 参数错误 |
| `int32_t vloc_start(const char *pairing_path, const char *host, const char *ddi_dir)` | 启动经典 Lockdown 引擎（旧配对格式兼容回退） | `0` 成功，`-1` 参数错误，`-2` 配对文件无效 |
| `int32_t vloc_set(double lat, double lon, int32_t is_gcj)` | 设置或实时更新目标经纬度；`is_gcj != 0` 时自动将 `GCJ-02` 转为 `WGS-84` | `0` 成功，`-1` 经纬度越界，`-3` 引擎未启动 |
| `int32_t vloc_clear(void)` | 停止模拟并恢复系统真实定位（后台工作线程保持待命） | `0` 成功，`-3` 引擎未启动 |
| `void vloc_stop(void)` | 清除模拟定位并彻底关闭后台引擎线程 | 无 |
| `char *vloc_status_json(void)` | 获取当前状态 JSON：`{"phase":"idle\|connecting\|mounting\|active\|reconnecting\|error","message":"...","lat":..,"lon":..,"reconnects":n}` | 堆分配字符串指针（需调用 `vloc_free_string` 释放） |
| `void vloc_free_string(char *s)` | 释放 `vloc_status_json` 返回的 C 字符串内存 | 无 |
| `int32_t vloc_check_pairing(const char *path)` | 校验配对文件格式有效性 | `1` 有效 RPPairing，`0` 有效旧版 Lockdown，`-2` 无效或不存在 |

---

## Mac 命令行工具 `vloc-cli` 完整用法

在 `core/` 目录下编译运行：

```bash
cd core
cargo build --release
```

| 命令 | 用途与参数说明 |
|---|---|
| `./target/release/vloc-cli push-rppair [bundle_id] [--file rp_pairing.plist]` | **推荐**：通过 USB 生成 RPPairing 凭据（或通过 `--file` 复用已有文件），自动查找手机上的「虚拟定位」App 并通过 `HouseArrest + AFC` 直接写入沙箱 `/Library/Application Support/rp_pairing.plist` |
| `./target/release/vloc-cli rppair <out.plist>` | 通过 USB 与手机握手生成 iOS 17.4~27+ `RPPairing` 配对文件并保存到指定路径 |
| `./target/release/vloc-cli pair <out.plist>` | 从 Mac `usbmuxd` 导出传统 Lockdown 配对记录（含设备 UDID） |
| `./target/release/vloc-cli set <lat> <lon> [--gcj] [--ddi DIR] [--host IP --pairing FILE]` | 在 Mac 上直接测试模拟定位（默认走 USB；加 `--gcj` 自动做高德/中国区地图坐标纠偏；按 `Ctrl-C` 自动停止并恢复真实定位） |
| `./target/release/vloc-cli clear [--host IP --pairing FILE]` | 一次性连接设备并清除模拟定位，立即恢复真实 GPS |

示例（在 Mac 上通过 USB 实测天安门 GCJ-02 坐标模拟）：

```bash
./target/release/vloc-cli set 39.908722 116.397499 --gcj
```

---

## 从源码编译与打包

### 方式一：GitHub Actions 云端零 Xcode 自动构建

仓库已配置 [`.github/workflows/build-ipa.yml`](.github/workflows/build-ipa.yml)：
1. 推送代码到 `main` 分支，或在 GitHub 仓库 `Actions → Build Unsigned iOS IPA` 页面点击 **Run workflow**；
2. 云端 `macos-15` Runner 会自动安装 `aarch64-apple-ios` Rust 工具链、编译 `libvloc_core.a`、通过 `XcodeGen` 生成工程并打包未签名 `VLoc.ipa`；
3. 构建完成后在 Workflow Run 页面底部 Artifacts 下载 `VLoc-unsigned-ipa` 即可。

### 方式二：本地 macOS 编译

环境依赖：Rust 工具链（含 `aarch64-apple-ios` target）、Xcode 16+、（可选）`xcodegen`。

```bash
# 1. 安装 iOS 真机 Rust 编译目标并运行核心单元测试
rustup target add aarch64-apple-ios
(cd core && cargo test)

# 2. 编译 iOS 真机静态库 build/ios/libvloc_core.a
./scripts/build-rust-ios.sh

# 3. （如修改了 ios/project.yml）重新生成 Xcode 工程
(cd ios && xcodegen generate)

# 4. 归档无签名 xcarchive 并打包 VLoc.ipa
xcodebuild clean archive \
  -project ios/VLoc.xcodeproj \
  -scheme VLoc \
  -configuration Release \
  -destination 'generic/platform=iOS' \
  -archivePath "$PWD/build/VLoc.xcarchive" \
  SKIP_RUST_BUILD=1 \
  CODE_SIGN_IDENTITY="" \
  CODE_SIGNING_REQUIRED=NO \
  CODE_SIGNING_ALLOWED=NO \
  AD_HOC_CODE_SIGNING_ALLOWED=NO

mkdir -p build/ipa/Payload dist
cp -R build/VLoc.xcarchive/Products/Applications/VLoc.app build/ipa/Payload/
(cd build/ipa && zip -qr ../../dist/VLoc.ipa Payload)
```

---

## 常见问题排查

| 现象 / 提示信息 | 原因与解决办法 |
|---|---|
| `未扫描到 _remotepairing._tcp 端口` | 1. 确认 **Clash Mi（`loopback.yaml`）或 LocalDevVPN** 已开启连接；<br>2. 确认手机 **Wi-Fi 已开启**（Bonjour 广播依赖局域网接口激活）；<br>3. 检查 `系统设置 → 隐私与安全性 → 本地网络` 中已开启「虚拟定位」开关。 |
| `10.7.0.1 回环连接被重置` / `ConnectionReset (os error 54)` | 1. **Clash Mi 用户头号原因**：未关闭 TUN 覆写导致 `loopback-address: 10.7.0.1` 被抹掉——进入 Clash Mi **「核心覆写 → TUN」关闭「覆写」**，点击配置更新 `loopback.yaml` 后重新开启 VPN；<br>2. **未导入配对凭据（首页右上角显示橙色 ⚠️）**：iOS 17.4~26 首次使用必须先通过电脑生成并导入 `rp_pairing.plist`（见上方第 3 步），导入成功后右上角会变为齿轮图标 `⚙️`。 |
| `连不上 10.7.0.1` / `连接超时` | 回环 VPN 未连接或被系统后台断开，重新打开 Clash Mi / LocalDevVPN 开启连接；确认设置页中设备地址为 `10.7.0.1`、手动端口留空（使用自动 Bonjour 扫描）。 |
| `未导入 RPPairing 配对文件` / `配对凭据无效` | 尚未导入 `rp_pairing.plist`，或系统升级、重置信任、误导入旧版 Lockdown 配对文件导致认证失败；请用 `vloc-cli push-rppair`（或复用 SideStore / StikDebug 生成的 RPPairing 文件）重新导入，必要时重启手机后重试。 |
| `请在 设置→隐私与安全性 中开启开发者模式` | iOS 16+ 必须开启开发者模式并重启确认后，DDI 与 DVT 服务才会开放。 |
| `开发者服务未就绪：请先在设置中下载开发者镜像 DDI` | 手机重启后 DDI 已卸载且本地尚未缓存镜像；请在 App「设置 → 3. 开发者镜像 DDI」点击下载（首次挂载时需保持手机可访问外网以完成 Apple TSS 签名）。 |
| 模拟位置与国内地图选点相差几百米 | 请在 App「设置 → 4. 坐标纠偏」中确认已开启 **「中国区坐标纠偏 (GCJ-02 → WGS-84)」**；若手动输入的是纯 GPS `WGS-84` 原始坐标，则应关闭该开关。 |
| 切到后台一段时间后定位恢复真实位置 | 请在 `系统设置 → 隐私与安全性 → 定位服务 → 虚拟定位` 中将权限设为 **「始终」**，以便后台定位保活机制维持 DVT 连接不断开。 |

---

## 免责声明与许可

- 本项目仅供 iOS 应用开发、LBS 定位功能测试与协议学习研究使用，请勿用于任何违反法律法规或第三方平台服务条款的用途。
- 基于 [MIT License](LICENSE) 开源。
