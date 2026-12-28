import SwiftUI
import UniformTypeIdentifiers

struct SettingsView: View {
    @EnvironmentObject var engine: Engine
    @ObservedObject private var updater = AppUpdater.shared
    @Environment(\.dismiss) private var dismiss
    @State private var importing = false
    @State private var error: String?

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    row("RPPairing 配对凭据", ok: engine.hasRpPairing, detail: engine.hasRpPairing ? "已就绪" : "首次自动配对或导入")
                    Button(engine.hasRpPairing ? "重新导入 RPPairing 文件" : "导入 RPPairing 文件") { importing = true }
                    if let error { Text(error).font(.caption).foregroundStyle(.red) }
                } header: { Text("1. RPPairing 凭据") } footer: {
                    Text("iOS 17.4~27+ 独立模式需要 RPPairing 凭据（未导入时首页右上角显示橙色 ⚠️）。iOS 17.4~26 首次请用电脑端 `vloc-cli push-rppair` 自动写入或导入 `rp_pairing.plist`；iOS 27 可直接点「开始虚拟定位」触发本机自动配对。")
                }

                Section {
                    row("回环 VPN (Clash Mi / LocalDevVPN)", ok: nil, detail: "需保持已连接")
                    LabeledContent("设备地址") {
                        TextField("10.7.0.1", text: $engine.host)
                            .multilineTextAlignment(.trailing).keyboardType(.numbersAndPunctuation)
                            .font(.system(.body, design: .monospaced))
                    }
                    LabeledContent("手动端口（可选）") {
                        TextField("自动 Bonjour 扫描", text: $engine.manualPort)
                            .multilineTextAlignment(.trailing).keyboardType(.numberPad)
                            .font(.system(.body, design: .monospaced))
                    }
                    if !engine.lastPorts.isEmpty {
                        LabeledContent("最近扫描端口") {
                            Text(engine.lastPorts).font(.caption.monospaced()).foregroundStyle(.secondary)
                        }
                    }
                } header: { Text("2. 回环 VPN 与端口") } footer: {
                    Text("请保持 Clash Mi（导入 loopback.yaml 并在「核心覆写 → TUN」关闭覆写）或 LocalDevVPN 处于已连接状态，同时开启 Wi-Fi 并在 设置→隐私与安全性→本地网络 中允许本 App。")
                }

                Section {
                    row("开发者磁盘镜像", ok: engine.hasDDI, detail: engine.hasDDI ? "已下载" : "未下载")
                    Button(engine.hasDDI ? "重新下载" : "下载（约 20MB）") { Task { await engine.downloadDDI() } }
                        .disabled(engine.ddiProgress?.hasPrefix("下载 ") == true)
                    if let p = engine.ddiProgress { Text(p).font(.caption).foregroundStyle(.secondary) }
                } header: { Text("3. 开发者镜像 DDI") } footer: {
                    Text("重启手机后镜像会卸载，App 会通过安全隧道自动挂载。如果其它工具已挂载，可跳过。")
                }

                Section {
                    Toggle("中国区坐标纠偏 (GCJ-02 → WGS-84)", isOn: $engine.convertGCJ02)
                } header: { Text("4. 坐标纠偏") } footer: {
                    Text("中国大陆地图默认使用高德 GCJ-02 坐标，开启后会自动转为 GPS 原始坐标避免偏移数百米。若直接输入 WGS-84 坐标可关闭。")
                }

                Section {
                    row("开发者模式", ok: nil, detail: "设置 → 隐私与安全性")
                } header: { Text("5. 系统设置") }

                Section {
                    LabeledContent("当前版本") {
                        Text("v\(updater.currentVersion)")
                            .font(.system(.body, design: .monospaced))
                            .foregroundStyle(.secondary)
                    }
                    if let up = updater.availableUpdate {
                        Button { updater.installLatest() } label: {
                            Label("升级到 v\(up.version)", systemImage: "arrow.down.circle.fill")
                                .font(.body.weight(.semibold))
                        }
                    } else {
                        Button {
                            Task { await updater.checkForUpdates(manual: true) }
                        } label: {
                            HStack {
                                Text(updater.isChecking ? "正在检查更新…" : "检查更新")
                                Spacer()
                                if updater.isChecking { ProgressView() }
                            }
                        }
                        .disabled(updater.isChecking)
                    }

                    Button { updater.subscribeAutoUpdate() } label: {
                        Label("添加自动更新源", systemImage: "bell.badge")
                    }

                    if let msg = updater.checkMessage {
                        Text(msg).font(.caption).foregroundStyle(.secondary)
                    }
                } header: { Text("6. 软件更新") } footer: {
                    Text("有新版本时点击「升级」会自动跳转签名工具覆盖安装，原有配对凭据与 DDI 会自动保留。")
                }
            }
            .navigationTitle("设置")
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("完成") { dismiss() } } }
            .fileImporter(isPresented: $importing, allowedContentTypes: [.propertyList, .data, .item]) { result in
                do {
                    try engine.importPairing(from: result.get())
                    error = nil
                } catch let e { error = e.localizedDescription }
            }
        }
    }

    private func row(_ title: String, ok: Bool?, detail: String) -> some View {
        HStack {
            if let ok {
                Image(systemName: ok ? "checkmark.circle.fill" : "circle.dashed")
                    .foregroundStyle(ok ? .green : .secondary)
            } else {
                Image(systemName: "info.circle").foregroundStyle(.blue)
            }
            Text(title)
            Spacer()
            Text(detail).foregroundStyle(.secondary)
        }
    }
}
