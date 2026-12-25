import Foundation
import CoreLocation
import Combine

/// Rust 引擎状态（对应 vloc_status_json）
struct EngineStatus: Decodable, Equatable {
    var phase: String = "idle"
    var message: String = "未启动"
    var lat: Double?
    var lon: Double?
    var reconnects: Int = 0

    var isActive: Bool { phase == "active" }
    var isBusy: Bool { ["connecting", "mounting", "reconnecting"].contains(phase) }
}

/// Swift ⇄ Rust 桥 + 后台保活
@MainActor
final class Engine: NSObject, ObservableObject {
    static let shared = Engine()

    @Published var status = EngineStatus()
    @Published var hasPairing = false
    @Published var hasDDI = false
    @Published var ddiProgress: String?
    @Published var host: String = UserDefaults.standard.string(forKey: "host") ?? "10.7.0.1" {
        didSet {
            UserDefaults.standard.set(host, forKey: "host")
            vloc_stop()
            started = false
        }
    }
    @Published var convertGCJ02: Bool = UserDefaults.standard.object(forKey: "convertGCJ02") as? Bool ?? true {
        didSet { UserDefaults.standard.set(convertGCJ02, forKey: "convertGCJ02") }
    }

    private var started = false
    private var timer: Timer?
    private let keepAlive = CLLocationManager()

    // MARK: 文件位置
    static var supportDir: URL {
        let u = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        try? FileManager.default.createDirectory(at: u, withIntermediateDirectories: true)
        return u
    }
    static var pairingURL: URL { supportDir.appendingPathComponent("pairing.plist") }
    static var ddiDir: URL { supportDir.appendingPathComponent("DDI", isDirectory: true) }
    static let ddiFiles = ["Image.dmg", "Image.dmg.trustcache", "BuildManifest.plist"]
    /// 社区维护的个性化 DDI（与 Xcode 自带一致）
    static let ddiBase = "https://github.com/doronz88/DeveloperDiskImage/raw/main/PersonalizedImages/Xcode_iOS_DDI_Personalized/"

    override init() {
        super.init()
        refreshFiles()
        keepAlive.delegate = self
        keepAlive.desiredAccuracy = kCLLocationAccuracyThreeKilometers
        keepAlive.distanceFilter = CLLocationDistanceMax
        timer = Timer.scheduledTimer(withTimeInterval: 0.8, repeats: true) { _ in
            Task { @MainActor in Engine.shared.poll() }
        }
    }

    func refreshFiles() {
        hasPairing = vloc_check_pairing(Self.pairingURL.path) == 0
        hasDDI = Self.ddiFiles.allSatisfy {
            FileManager.default.fileExists(atPath: Self.ddiDir.appendingPathComponent($0).path)
        }
    }

    // MARK: 配对文件
    func importPairing(from url: URL) throws {
        let access = url.startAccessingSecurityScopedResource()
        defer { if access { url.stopAccessingSecurityScopedResource() } }
        let data = try Data(contentsOf: url)
        let tmp = Self.supportDir.appendingPathComponent("pairing.tmp")
        try data.write(to: tmp)
        guard vloc_check_pairing(tmp.path) == 0 else {
            try? FileManager.default.removeItem(at: tmp)
            throw NSError(domain: "vloc", code: -2, userInfo: [NSLocalizedDescriptionKey: "不是有效的配对文件"])
        }
        try? FileManager.default.removeItem(at: Self.pairingURL)
        try FileManager.default.moveItem(at: tmp, to: Self.pairingURL)
        started = false
        refreshFiles()
    }

    // MARK: DDI 下载
    func downloadDDI() async {
        try? FileManager.default.createDirectory(at: Self.ddiDir, withIntermediateDirectories: true)
        do {
            for (i, name) in Self.ddiFiles.enumerated() {
                ddiProgress = "下载 \(i + 1)/\(Self.ddiFiles.count)：\(name)"
                let (tmp, resp) = try await URLSession.shared.download(from: URL(string: Self.ddiBase + name)!)
                guard (resp as? HTTPURLResponse)?.statusCode == 200 else { throw URLError(.badServerResponse) }
                let dst = Self.ddiDir.appendingPathComponent(name)
                try? FileManager.default.removeItem(at: dst)
                try FileManager.default.moveItem(at: tmp, to: dst)
            }
            ddiProgress = nil
        } catch {
            ddiProgress = "下载失败：\(error.localizedDescription)"
        }
        started = false
        refreshFiles()
    }

    // MARK: 控制
    private func ensureStarted() -> Bool {
        if started { return true }
        let r = vloc_start(Self.pairingURL.path, host, hasDDI ? Self.ddiDir.path : nil)
        started = (r == 0)
        if !started { status.message = r == -2 ? "配对文件无效" : "启动失败(\(r))" ; status.phase = "error" }
        return started
    }

    /// coordinate：地图上的坐标（开启纠偏时按中国区 GCJ-02 转 WGS-84，境外坐标自动保持不变）
    func simulate(_ c: CLLocationCoordinate2D) {
        guard ensureStarted() else { return }
        _ = vloc_set(c.latitude, c.longitude, convertGCJ02 ? 1 : 0)
        startKeepAlive()
    }

    func stop() {
        _ = vloc_clear()
        stopKeepAlive()
    }

    private func poll() {
        guard let p = vloc_status_json() else { return }
        defer { vloc_free_string(p) }
        if let s = try? JSONDecoder().decode(EngineStatus.self, from: Data(String(cString: p).utf8)), s != status {
            status = s
        }
    }

    // MARK: 后台保活：持有后台定位会话让 App 不被挂起，从而保持与设备服务的连接
    private func startKeepAlive() {
        if keepAlive.authorizationStatus == .notDetermined { keepAlive.requestAlwaysAuthorization() }
        keepAlive.allowsBackgroundLocationUpdates = true
        keepAlive.pausesLocationUpdatesAutomatically = false
        keepAlive.showsBackgroundLocationIndicator = true
        keepAlive.startUpdatingLocation()
    }

    private func stopKeepAlive() {
        keepAlive.stopUpdatingLocation()
        keepAlive.allowsBackgroundLocationUpdates = false
    }
}

extension Engine: CLLocationManagerDelegate {
    nonisolated func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {}
    nonisolated func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {}
}
