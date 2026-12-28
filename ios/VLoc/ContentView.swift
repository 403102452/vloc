import SwiftUI
import MapKit
import UIKit

struct ContentView: View {
    @EnvironmentObject var engine: Engine
    @StateObject private var updater = AppUpdater.shared
    @State private var camera: MapCameraPosition = .region(MKCoordinateRegion(
        center: CLLocationCoordinate2D(latitude: 39.908722, longitude: 116.397499),
        span: MKCoordinateSpan(latitudeDelta: 0.02, longitudeDelta: 0.02)))
    @State private var pin = CLLocationCoordinate2D(latitude: 39.908722, longitude: 116.397499)
    @State private var query = ""
    @State private var results: [MKMapItem] = []
    @State private var showSettings = false
    @State private var editing = false
    @State private var latText = ""
    @State private var lonText = ""

    var body: some View {
        ZStack(alignment: .top) {
            MapReader { proxy in
                Map(position: $camera) {
                    Annotation("", coordinate: pin, anchor: .bottom) {
                        PinView(active: engine.status.isActive)
                    }
                }
                .mapControls { MapCompass(); MapScaleView() }
                .onTapGesture { pt in
                    if let c = proxy.convert(pt, from: .local) { pin = c; hideKeyboard() }
                }
                .ignoresSafeArea()
            }

            VStack(spacing: 8) {
                searchBar
                if updater.shouldShowBanner, let up = updater.availableUpdate {
                    updateBanner(up)
                }
                if !results.isEmpty { resultList }
            }
            .padding(.horizontal, 14)
            .padding(.top, 6)

            VStack { Spacer(); controlCard }
        }
        .sheet(isPresented: $showSettings) { SettingsView().environmentObject(engine) }
        .onAppear { if !engine.hasPairing { showSettings = true } }
        .task { await updater.checkOnLaunch() }
    }

    // MARK: 新版本免电脑一键更新横幅
    private func updateBanner(_ up: ReleaseUpdate) -> some View {
        HStack(spacing: 10) {
            Image(systemName: "arrow.down.circle.fill")
                .font(.title3)
                .foregroundStyle(.blue)
            VStack(alignment: .leading, spacing: 2) {
                Text("发现新版本 v\(up.version)")
                    .font(.subheadline.weight(.semibold))
                Text(up.notes.isEmpty ? "覆盖安装自动保留配对凭据与 DDI，无需连电脑" : up.notes)
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            }
            Spacer(minLength: 4)
            Menu {
                Button { updater.installViaSideStore() } label: {
                    Label("通过 SideStore 免电脑更新", systemImage: "iphone.and.arrow.forward")
                }
                Button { updater.installViaFeather() } label: {
                    Label("通过 Feather 免电脑更新", systemImage: "sparkles")
                }
                Button { updater.installViaAltStore() } label: {
                    Label("通过 AltStore 更新", systemImage: "arrow.triangle.2.circlepath")
                }
                Divider()
                Button { updater.downloadIPADirectly() } label: {
                    Label("浏览器直接下载 VLoc.ipa", systemImage: "safari")
                }
            } label: {
                Text("一键更新")
                    .font(.caption.weight(.semibold))
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
                    .background(Color.blue, in: Capsule())
                    .foregroundStyle(.white)
            }
            Button { updater.dismissBanner() } label: {
                Image(systemName: "xmark")
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.secondary)
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 9)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
        .shadow(color: .black.opacity(0.08), radius: 10, y: 3)
    }

    // MARK: 搜索
    private var searchBar: some View {
        HStack(spacing: 10) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField("搜索地点或地址", text: $query)
                .submitLabel(.search)
                .onSubmit(search)
            if !query.isEmpty {
                Button { query = ""; results = [] } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(.tertiary) }
            }
            Divider().frame(height: 20)
            Button { showSettings = true } label: {
                Image(systemName: engine.hasPairing ? "gearshape" : "exclamationmark.triangle.fill")
                    .foregroundStyle(engine.hasPairing ? Color.primary : Color.orange)
            }
        }
        .padding(.horizontal, 14).frame(height: 48)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
        .shadow(color: .black.opacity(0.08), radius: 12, y: 4)
    }

    private var resultList: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(results, id: \.self) { item in
                    Button {
                        let c = item.placemark.coordinate
                        pin = c
                        camera = .region(MKCoordinateRegion(center: c, span: MKCoordinateSpan(latitudeDelta: 0.01, longitudeDelta: 0.01)))
                        results = []; hideKeyboard()
                    } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.name ?? "").font(.subheadline.weight(.medium))
                            Text(item.placemark.title ?? "").font(.caption).foregroundStyle(.secondary).lineLimit(1)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 10).padding(.horizontal, 14)
                    }
                    .buttonStyle(.plain)
                    Divider().padding(.leading, 14)
                }
            }
        }
        .frame(maxHeight: 280)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
    }

    private func search() {
        let q = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !q.isEmpty else { results = []; return }
        let req = MKLocalSearch.Request()
        req.naturalLanguageQuery = q
        if let region = camera.region { req.region = region }
        Task {
            let resp = try? await MKLocalSearch(request: req).start()
            results = resp?.mapItems ?? []
        }
    }

    // MARK: 控制卡片
    private var controlCard: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                StatusDot(status: engine.status)
                Text(engine.status.isActive ? "模拟定位生效中" : "选择位置")
                    .font(.headline)
                Spacer()
                Button { startEdit() } label: { Image(systemName: "square.and.pencil") }
                    .buttonStyle(.bordered).clipShape(Circle())
            }

            if editing {
                HStack {
                    TextField("纬度", text: $latText).keyboardType(.numbersAndPunctuation)
                    TextField("经度", text: $lonText).keyboardType(.numbersAndPunctuation)
                    Button("确定") { applyEdit() }.buttonStyle(.borderedProminent)
                }
                .textFieldStyle(.roundedBorder).font(.system(.body, design: .monospaced))
            } else {
                HStack(spacing: 10) {
                    CoordBox(title: "纬度 Latitude", value: pin.latitude)
                    CoordBox(title: "经度 Longitude", value: pin.longitude)
                }
            }

            VStack(alignment: .leading, spacing: 2) {
                Text(engine.status.message)
                    .font(.caption).foregroundStyle(.secondary).lineLimit(4)
                if let lat = engine.status.lat, let lon = engine.status.lon {
                    Text(String(format: "已注入 WGS-84：%.6f, %.6f", lat, lon))
                        .font(.caption2.monospaced()).foregroundStyle(.tertiary)
                }
            }

            HStack(spacing: 10) {
                Button { engine.simulate(pin) } label: {
                    Label(engine.status.isActive ? "移动到此处" : "开始虚拟定位", systemImage: "location.north.fill")
                        .frame(maxWidth: .infinity).frame(height: 50)
                }
                .buttonStyle(.borderedProminent)
                .disabled(engine.status.isBusy)

                Button { engine.stop() } label: {
                    Label("停止", systemImage: "stop.fill").frame(height: 50).padding(.horizontal, 8)
                }
                .buttonStyle(.bordered).tint(.red)
                .disabled(!(engine.status.isActive || engine.status.isBusy))
            }
            .font(.body.weight(.semibold))
        }
        .padding(18)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 26, style: .continuous))
        .shadow(color: .black.opacity(0.12), radius: 20, y: 6)
        .padding(.horizontal, 12).padding(.bottom, 8)
    }

    private func startEdit() {
        latText = String(format: "%.6f", pin.latitude)
        lonText = String(format: "%.6f", pin.longitude)
        editing.toggle()
    }

    private func applyEdit() {
        if let a = Double(latText), let b = Double(lonText), abs(a) <= 90, abs(b) <= 180 {
            pin = CLLocationCoordinate2D(latitude: a, longitude: b)
            camera = .region(MKCoordinateRegion(center: pin, span: MKCoordinateSpan(latitudeDelta: 0.01, longitudeDelta: 0.01)))
        }
        editing = false; hideKeyboard()
    }

    private func hideKeyboard() {
        UIApplication.shared.sendAction(#selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
    }
}

// MARK: - 组件
struct PinView: View {
    var active: Bool
    @State private var pulse = false
    var body: some View {
        ZStack(alignment: .bottom) {
            Ellipse().stroke(active ? Color.blue : Color.red, lineWidth: 2)
                .frame(width: pulse ? 46 : 22, height: pulse ? 16 : 8)
                .opacity(pulse ? 0 : 0.9)
                .offset(y: 4)
            Image(systemName: "mappin")
                .font(.system(size: 34, weight: .bold))
                .foregroundStyle(active ? Color.blue : Color.red)
                .shadow(radius: 2, y: 1)
        }
        .onAppear { withAnimation(.easeOut(duration: 1.4).repeatForever(autoreverses: false)) { pulse = true } }
    }
}

struct CoordBox: View {
    var title: String
    var value: Double
    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title).font(.caption).foregroundStyle(.secondary)
            Text(String(format: "%.6f", value)).font(.system(.title3, design: .monospaced).weight(.medium))
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(12)
        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 14, style: .continuous))
    }
}

struct StatusDot: View {
    var status: EngineStatus
    var color: Color {
        switch status.phase {
        case "active": .green
        case "connecting", "mounting": .blue
        case "reconnecting": .orange
        case "error": .red
        default: .gray
        }
    }
    var body: some View {
        Circle().fill(color).frame(width: 10, height: 10)
            .overlay(Circle().stroke(color.opacity(0.35), lineWidth: 5))
    }
}
