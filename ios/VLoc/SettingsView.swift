import SwiftUI
import UniformTypeIdentifiers

struct SettingsView: View {
    @EnvironmentObject var engine: Engine
    @ObservedObject private var updater = AppUpdater.shared
    @Environment(\.dismiss) private var dismiss
    @State private var importing = false
    @State private var error: String?
    @State private var showAdvanced = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Toggle("中国区坐标纠偏 (GCJ-02 → WGS-84)", isOn: $engine.convertGCJ02)
                } footer: {
                    Text("避免大陆地图偏移；直接输入 WGS-84 坐标时可关闭。")
                }

                Section {
                    row("RPPairing 凭据", ok: engine.hasRpPairing, detail: engine.hasRpPairing ? "已就绪" : "未导入")
                    Button(engine.hasRpPairing ? "重新导入配对文件" : "导入配对文件") { importing = true }
                    if let error { Text(error).font(.caption).foregroundStyle(.red) }

                    row("开发者镜像 DDI", ok: engine.hasDDI, detail: engine.hasDDI ? "已下载" : "未下载")
                    Button(engine.hasDDI ? "重新下载 DDI" : "下载 DDI（约 20MB）") { Task { await engine.downloadDDI() } }
                        .disabled(engine.ddiProgress?.hasPrefix("下载 ") == true)
                    if let p = engine.ddiProgress { Text(p).font(.caption).foregroundStyle(.secondary) }
                } header: { Text("运行环境") } footer: {
                    Text("使用前请保持回环 VPN（StosVPN / LocalDevVPN / Clash Mi）已连接。重启后需依赖 DDI 自动挂载。")
                }

                Section {
                    LabeledContent("当前版本") {
                        Text("v\(updater.currentVersion)")
                            .font(.system(.body, design: .monospaced))
                            .foregroundStyle(.secondary)
                    }

                    if let up = updater.availableUpdate {
                        Button { updater.openSideStoreForUpdate() } label: {
                            Label("去 SideStore 更新到 v\(up.version)", systemImage: "arrow.down.circle.fill")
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
                        Label("添加 SideStore 更新源（首次）", systemImage: "plus.app")
                    }

                    Button { updater.downloadIPAInBrowser() } label: {
                        Label("浏览器下载最新 IPA", systemImage: "arrow.down.doc")
                            .foregroundStyle(.secondary)
                    }

                    if let msg = updater.checkMessage {
                        Text(msg).font(.caption).foregroundStyle(.secondary)
                    }
                } header: { Text("软件更新") } footer: {
                    Text("最快捷方式：先点「添加 SideStore 更新源」并从源内安装一次；之后有新版时确保 StosVPN 亮绿点，在 SideStore 顶部直接点 Update 覆盖升级即可，原有配对与收藏自动保留。")
                }

                Section {
                    DisclosureGroup("高级网络（一般无需修改）", isExpanded: $showAdvanced) {
                        LabeledContent("设备地址") {
                            TextField("10.7.0.1", text: $engine.host)
                                .multilineTextAlignment(.trailing).keyboardType(.numbersAndPunctuation)
                                .font(.system(.body, design: .monospaced))
                        }
                        LabeledContent("手动端口") {
                            TextField("自动扫描", text: $engine.manualPort)
                                .multilineTextAlignment(.trailing).keyboardType(.numberPad)
                                .font(.system(.body, design: .monospaced))
                        }
                        if !engine.lastPorts.isEmpty {
                            LabeledContent("最近端口") {
                                Text(engine.lastPorts).font(.caption.monospaced()).foregroundStyle(.secondary)
                            }
                        }
                    }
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

    private func row(_ title: String, ok: Bool, detail: String) -> some View {
        HStack {
            Image(systemName: ok ? "checkmark.circle.fill" : "circle.dashed")
                .foregroundStyle(ok ? .green : .secondary)
            Text(title)
            Spacer()
            Text(detail).foregroundStyle(.secondary)
        }
    }
}
