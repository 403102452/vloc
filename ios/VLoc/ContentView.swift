import SwiftUI
import MapKit
import UIKit

struct ContentView: View {
    @EnvironmentObject var engine: Engine
    @StateObject private var updater = AppUpdater.shared
    @StateObject private var favorites = FavoriteStore.shared
    @State private var camera: MapCameraPosition = .region(MKCoordinateRegion(
        center: CLLocationCoordinate2D(latitude: 39.908722, longitude: 116.397499),
        span: MKCoordinateSpan(latitudeDelta: 0.02, longitudeDelta: 0.02)))
    @State private var pin = CLLocationCoordinate2D(latitude: 39.908722, longitude: 116.397499)
    @State private var selectedLabel = ""
    @State private var selectedSubtitle = ""
    @State private var query = ""
    @State private var results: [MKMapItem] = []
    @State private var showSettings = false
    @State private var showFavorites = false
    @State private var showAddFavorite = false
    @State private var favoriteNameInput = ""
    @State private var editing = false
    @State private var latText = ""
    @State private var lonText = ""

    private var matchedFavorite: FavoritePlace? {
        favorites.match(coordinate: pin)
    }

    var body: some View {
        ZStack(alignment: .top) {
            MapReader { proxy in
                Map(position: $camera) {
                    ForEach(favorites.places) { place in
                        Annotation(place.name, coordinate: place.coordinate, anchor: .center) {
                            Button {
                                focus(on: place.coordinate, name: place.name, subtitle: place.subtitle)
                            } label: {
                                Image(systemName: "star.circle.fill")
                                    .font(.title3)
                                    .foregroundStyle(.orange, .white)
                                    .shadow(radius: 2, y: 1)
                            }
                            .buttonStyle(.plain)
                        }
                    }

                    Annotation("", coordinate: pin, anchor: .bottom) {
                        PinView(active: engine.status.isActive)
                    }
                }
                .mapControls { MapCompass(); MapScaleView() }
                .onTapGesture { pt in
                    if let c = proxy.convert(pt, from: .local) {
                        pin = c
                        selectedLabel = ""
                        selectedSubtitle = ""
                        hideKeyboard()
                    }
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
        .sheet(isPresented: $showFavorites) {
            FavoritesSheet(
                store: favorites,
                onSelect: { place, startNow in
                    focus(on: place.coordinate, name: place.name, subtitle: place.subtitle)
                    showFavorites = false
                    if startNow {
                        engine.simulate(place.coordinate)
                    }
                }
            )
            .presentationDetents([.medium, .large])
            .presentationDragIndicator(.visible)
        }
        .alert("收藏当前地点", isPresented: $showAddFavorite) {
            TextField("例如：公司、家里", text: $favoriteNameInput)
            Button("取消", role: .cancel) {}
            Button("保存") {
                favorites.add(name: favoriteNameInput, subtitle: selectedSubtitle, coordinate: pin)
            }
        } message: {
            Text(String(format: "%.6f, %.6f", pin.latitude, pin.longitude))
        }
        .onAppear { if !engine.hasPairing { showSettings = true } }
        .task { await updater.checkOnLaunch() }
    }

    // MARK: 新版本更新横幅
    private func updateBanner(_ up: ReleaseUpdate) -> some View {
        HStack(spacing: 10) {
            Image(systemName: "arrow.down.circle.fill")
                .font(.title3)
                .foregroundStyle(.blue)
            VStack(alignment: .leading, spacing: 2) {
                Text("发现新版本 v\(up.version)")
                    .font(.subheadline.weight(.semibold))
                Text("在 SideStore 一键覆盖升级，保留配置")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            }
            Spacer(minLength: 4)
            Button { updater.openSideStoreForUpdate() } label: {
                Text("去更新")
                    .font(.caption.weight(.semibold))
                    .padding(.horizontal, 12)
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

    // MARK: 搜索栏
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
            Button { showFavorites = true } label: {
                Image(systemName: favorites.places.isEmpty ? "star" : "star.fill")
                    .foregroundStyle(favorites.places.isEmpty ? Color.primary : Color.orange)
            }
            .accessibilityLabel("收藏地点")
            Button { showSettings = true } label: {
                Image(systemName: engine.hasPairing ? "gearshape" : "exclamationmark.triangle.fill")
                    .foregroundStyle(engine.hasPairing ? Color.primary : Color.orange)
            }
            .accessibilityLabel("设置")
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
                        focus(
                            on: item.placemark.coordinate,
                            name: item.name ?? "",
                            subtitle: item.placemark.title ?? ""
                        )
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

    private func focus(on coord: CLLocationCoordinate2D, name: String = "", subtitle: String = "") {
        pin = coord
        selectedLabel = name
        selectedSubtitle = subtitle
        camera = .region(MKCoordinateRegion(
            center: coord,
            span: MKCoordinateSpan(latitudeDelta: 0.01, longitudeDelta: 0.01)
        ))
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
            HStack(spacing: 8) {
                StatusDot(status: engine.status)
                VStack(alignment: .leading, spacing: 1) {
                    Text(engine.status.isActive ? "模拟定位生效中" : "选择位置")
                        .font(.headline)
                    if let fav = matchedFavorite {
                        Text("已收藏：\(fav.name)")
                            .font(.caption2)
                            .foregroundStyle(.orange)
                    } else if !selectedLabel.isEmpty {
                        Text(selectedLabel)
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                            .lineLimit(1)
                    }
                }
                Spacer()
                Button { toggleFavorite() } label: {
                    Image(systemName: matchedFavorite != nil ? "star.fill" : "star")
                        .foregroundStyle(matchedFavorite != nil ? Color.orange : Color.primary)
                }
                .buttonStyle(.bordered).clipShape(Circle())
                .accessibilityLabel(matchedFavorite != nil ? "取消收藏" : "收藏此地点")

                Button { startEdit() } label: { Image(systemName: "square.and.pencil") }
                    .buttonStyle(.bordered).clipShape(Circle())
                    .accessibilityLabel("手动输入坐标")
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

    private func toggleFavorite() {
        if let existing = matchedFavorite {
            favorites.remove(id: existing.id)
        } else {
            favoriteNameInput = selectedLabel.isEmpty ? "" : selectedLabel
            showAddFavorite = true
        }
    }

    private func startEdit() {
        latText = String(format: "%.6f", pin.latitude)
        lonText = String(format: "%.6f", pin.longitude)
        editing.toggle()
    }

    private func applyEdit() {
        if let a = Double(latText), let b = Double(lonText), abs(a) <= 90, abs(b) <= 180 {
            focus(on: CLLocationCoordinate2D(latitude: a, longitude: b))
        }
        editing = false; hideKeyboard()
    }

    private func hideKeyboard() {
        UIApplication.shared.sendAction(#selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
    }
}

// MARK: - 收藏地点弹窗
struct FavoritesSheet: View {
    @ObservedObject var store: FavoriteStore
    var onSelect: (FavoritePlace, Bool) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var renamingPlace: FavoritePlace?
    @State private var renameText = ""

    var body: some View {
        NavigationStack {
            Group {
                if store.places.isEmpty {
                    ContentUnavailableView(
                        "暂无收藏地点",
                        systemImage: "star.slash",
                        description: Text("在地图上选好位置后，点击底部卡片右上角的星标即可收藏")
                    )
                } else {
                    List {
                        ForEach(store.places) { place in
                            HStack(spacing: 12) {
                                Button {
                                    onSelect(place, false)
                                } label: {
                                    VStack(alignment: .leading, spacing: 3) {
                                        Text(place.name)
                                            .font(.body.weight(.medium))
                                            .foregroundStyle(.primary)
                                        if !place.subtitle.isEmpty {
                                            Text(place.subtitle)
                                                .font(.caption)
                                                .foregroundStyle(.secondary)
                                                .lineLimit(1)
                                        }
                                        Text(String(format: "%.6f, %.6f", place.latitude, place.longitude))
                                            .font(.caption2.monospaced())
                                            .foregroundStyle(.tertiary)
                                    }
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                    .contentShape(Rectangle())
                                }
                                .buttonStyle(.plain)

                                Button {
                                    onSelect(place, true)
                                } label: {
                                    Image(systemName: "location.north.circle.fill")
                                        .font(.title2)
                                        .foregroundStyle(.blue)
                                }
                                .buttonStyle(.plain)
                                .accessibilityLabel("立即定位到\(place.name)")
                            }
                            .swipeActions(edge: .trailing, allowsFullSwipe: true) {
                                Button(role: .destructive) {
                                    store.remove(id: place.id)
                                } label: {
                                    Label("删除", systemImage: "trash")
                                }
                                Button {
                                    renamingPlace = place
                                    renameText = place.name
                                } label: {
                                    Label("重命名", systemImage: "pencil")
                                }
                                .tint(.orange)
                            }
                        }
                    }
                    .listStyle(.insetGrouped)
                }
            }
            .navigationTitle("收藏地点")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("完成") { dismiss() }
                }
            }
            .alert("重命名地点", isPresented: Binding(
                get: { renamingPlace != nil },
                set: { if !$0 { renamingPlace = nil } }
            )) {
                TextField("地点名称", text: $renameText)
                Button("取消", role: .cancel) { renamingPlace = nil }
                Button("保存") {
                    if let p = renamingPlace {
                        store.rename(id: p.id, to: renameText)
                    }
                    renamingPlace = nil
                }
            }
        }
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
