# vloc · iOS 手机端独立虚拟定位（Rust 核心）

基于 **LocalDevVPN 回环 VPN + 配对文件 + Apple 开发者服务模拟定位**。不需要越狱，也不需要在本地安装 Xcode（支持 GitHub Actions 云端自动打包 `.ipa`），首次配置完成后完全脱离电脑使用。

```
iPhone
 ├─ LocalDevVPN（App Store）   10.7.0.1 → 手机自身的 lockdownd
 └─ 虚拟定位 App（本项目）
      ├─ SwiftUI：地图点选 / 搜索 / 手动输入坐标 / 纠偏开关 / 开始-停止
      └─ Rust 核心 libvloc_core.a
           配对文件 → Heartbeat 心跳保活 → CoreDeviceProxy 隧道 → RSD → DVT LocationSimulation
           自动挂载 DDI · 4s 坐标保活 · 断线指数退避重连 · GCJ-02 → WGS-84
```

## 目录

| 路径 | 说明 |
|---|---|
| `core/` | Rust 核心（C ABI 见 `core/include/vloc.h`）+ Mac 端 `vloc-cli` |
| `ios/` | SwiftUI App（`project.yml` 由 XcodeGen 生成 `VLoc.xcodeproj`） |
| `scripts/build-rust-ios.sh` | 编译 iOS 真机静态库 `libvloc_core.a` |
| `.github/workflows/build-ipa.yml` | GitHub Actions 自动产出未签名 `VLoc.ipa` |

## 零 Xcode 打包与安装流程

1. 推送代码到 GitHub `main` 分支（或在 Actions 页面手动点击 Run workflow），等待 3~5 分钟下载产物 `VLoc.ipa`。
2. **安装到手机（任选其一，均无需 Xcode）**：
   - 手机上已有签名工具（如带「签名」功能的 App / SideStore / Feather）：把 `VLoc.ipa` 传到手机后直接导入签名安装。
   - 使用 **iLoader**（`iloader.app`）在 Mac 上安装 **SideStore**，之后在手机上导入 `VLoc.ipa` 安装，每 7 天手机一键刷新续签。
3. **一次性生成配对文件（需数据线连 Mac 一次）**：
   ```bash
   cd core && cargo build --release
   ./target/release/vloc-cli pair ~/Desktop/pairing.plist
   ```
   把 `pairing.plist` 通过 AirDrop 传到手机，在 App 设置里导入。
4. （可选）先在 Mac 上验证链路：
   ```bash
   ./target/release/vloc-cli set 39.908722 116.397499 --gcj
   ```

## 日常使用（完全脱离电脑）

1. 打开 **LocalDevVPN** 点击 Connect；
2. 打开 **虚拟定位** → 地图选点或搜索 → 点击「开始虚拟定位」。
