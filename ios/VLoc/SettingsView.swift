import SwiftUI
import UniformTypeIdentifiers

struct SettingsView: View {
    @EnvironmentObject var engine: Engine
    @Environment(\.dismiss) private var dismiss
    @State private var importing = false
    @State private var error: String?

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    row("配对文件", ok: engine.hasPairing, detail: engine.hasPairing ? "已导入" : "未导入")
                    Button(engine.hasPairing ? "重新导入配对文件" : "导入配对文件") { importing = true }
                    if let error { Text(error).font(.caption).foregroundStyle(.red) }
                } header: { Text("1. 配对文件") } footer: {
                    Text("在 Mac 上用数据线连接手机，执行 `vloc-cli pair pairing.plist` 生成，再通过 AirDrop / 文件 App 导入。修改锁屏密码或还原网络设置后需重新生成。")
                }

                Section {
                    row("LocalDevVPN", ok: nil, detail: "需保持连接")
                    LabeledContent("设备地址") {
                        TextField("10.7.0.1", text: $engine.host)
                            .multilineTextAlignment(.trailing).keyboardType(.numbersAndPunctuation)
                            .font(.system(.body, design: .monospaced))
                    }
                } header: { Text("2. 回环 VPN") } footer: {
                    Text("从 App Store 安装 LocalDevVPN 并点击 Connect。它让 App 能在手机本地访问开发者服务，不走外网流量。")
                }

                Section {
                    row("开发者磁盘镜像", ok: engine.hasDDI, detail: engine.hasDDI ? "已下载" : "未下载")
                    Button(engine.hasDDI ? "重新下载" : "下载（约 20MB）") { Task { await engine.downloadDDI() } }
                        .disabled(engine.ddiProgress?.hasPrefix("下载 ") == true)
                    if let p = engine.ddiProgress { Text(p).font(.caption).foregroundStyle(.secondary) }
                } header: { Text("3. 开发者镜像 DDI") } footer: {
                    Text("重启手机后镜像会卸载，App 会自动重新挂载（需联网向 Apple 验证签名）。如果其它工具已挂载，可跳过。")
                }

                Section {
                    Toggle("中国区坐标纠偏 (GCJ-02 → WGS-84)", isOn: $engine.convertGCJ02)
                } header: { Text("4. 坐标纠偏") } footer: {
                    Text("中国大陆地图默认使用高德 GCJ-02 坐标，开启后会自动转为 GPS 原始坐标避免偏移数百米。若直接输入 WGS-84 坐标可关闭。")
                }

                Section {
                    row("开发者模式", ok: nil, detail: "设置 → 隐私与安全性")
                } header: { Text("5. 系统设置") }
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
