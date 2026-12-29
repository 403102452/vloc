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

/// Swift ⇄ Rust 桥 + Bonjour 端口解析 + 后台保活
@MainActor
final class Engine: NSObject, ObservableObject {
    static let shared = Engine()

    @Published var status = EngineStatus()
    @Published var hasRpPairing = false
    @Published var hasDDI = false
    @Published var ddiProgress: String?
    @Published var lastPorts: String = ""
    @Published var host: String = UserDefaults.standard.string(forKey: "host") ?? "10.7.0.1" {
        didSet {
            UserDefaults.standard.set(host, forKey: "host")
            vloc_stop()
            started = false
        }
    }
    @Published var manualPort: String = UserDefaults.standard.string(forKey: "manualPort") ?? "" {
        didSet {
            UserDefaults.standard.set(manualPort, forKey: "manualPort")
            vloc_stop()
            started = false
        }
    }
    @Published var convertGCJ02: Bool = UserDefaults.standard.object(forKey: "convertGCJ02") as? Bool ?? true {
        didSet { UserDefaults.standard.set(convertGCJ02, forKey: "convertGCJ02") }
    }

    /// 兼容旧视图引用
    var hasPairing: Bool { hasRpPairing }

    private var started = false
    private var timer: Timer?
    private let keepAlive = CLLocationManager()

    // MARK: 文件位置
    static var supportDir: URL {
        let u = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        try? FileManager.default.createDirectory(at: u, withIntermediateDirectories: true)
        return u
    }
    static var rpPairingURL: URL { supportDir.appendingPathComponent("rp_pairing.plist") }
    static var ddiDir: URL { supportDir.appendingPathComponent("DDI", isDirectory: true) }
    static let ddiFiles = ["Image.dmg", "Image.dmg.trustcache", "BuildManifest.plist"]
    static let ddiRawPath = "https://raw.githubusercontent.com/doronz88/DeveloperDiskImage/main/PersonalizedImages/Xcode_iOS_DDI_Personalized/"
    static let ddiBases = [
        "https://ghfast.top/" + ddiRawPath,
        "https://gh-proxy.com/" + ddiRawPath,
        ddiRawPath
    ]

    override init() {
        super.init()
        refreshFiles()
        keepAlive.delegate = self
        keepAlive.desiredAccuracy = kCLLocationAccuracyThreeKilometers
        keepAlive.distanceFilter = CLLocationDistanceMax
        timer = Timer.scheduledTimer(withTimeInterval: 0.6, repeats: true) { _ in
            Task { @MainActor in Engine.shared.poll() }
        }
    }

    func refreshFiles() {
        hasRpPairing = vloc_check_pairing(Self.rpPairingURL.path) == 1
        hasDDI = Self.ddiFiles.allSatisfy {
            FileManager.default.fileExists(atPath: Self.ddiDir.appendingPathComponent($0).path)
        }
    }

    // MARK: 配对文件导入（支持 RPPairing 格式）
    func importPairing(from url: URL) throws {
        let access = url.startAccessingSecurityScopedResource()
        defer { if access { url.stopAccessingSecurityScopedResource() } }
        let data = try Data(contentsOf: url)
        let tmp = Self.supportDir.appendingPathComponent("rp_pairing.tmp")
        try data.write(to: tmp)
        let kind = vloc_check_pairing(tmp.path)
        guard kind == 1 else {
            try? FileManager.default.removeItem(at: tmp)
            let msg = kind == 0
                ? "这是旧版 Lockdown 配对文件，iOS 17.4+ 独立模式需要 RPPairing 格式（用 vloc-cli rppair 或直接点击开始自动配对）"
                : "不是有效的 RPPairing 配对文件"
            throw NSError(domain: "vloc", code: -2, userInfo: [NSLocalizedDescriptionKey: msg])
        }
        try? FileManager.default.removeItem(at: Self.rpPairingURL)
        try FileManager.default.moveItem(at: tmp, to: Self.rpPairingURL)
        vloc_stop()
        started = false
        refreshFiles()
    }

    // MARK: DDI 下载（多源自动回退 + 超时控制）
    func downloadDDI() async {
        try? FileManager.default.createDirectory(at: Self.ddiDir, withIntermediateDirectories: true)
        let cfg = URLSessionConfiguration.ephemeral
        cfg.timeoutIntervalForRequest = 20
        cfg.timeoutIntervalForResource = 120
        let session = URLSession(configuration: cfg)
        defer { session.finishTasksAndInvalidate() }

        do {
            for (i, name) in Self.ddiFiles.enumerated() {
                ddiProgress = "下载 \(i + 1)/\(Self.ddiFiles.count)：\(name)…"
                var lastError: Error = URLError(.cannotConnectToHost)
                var downloadedTmp: URL?

                for base in Self.ddiBases {
                    guard let url = URL(string: base + name) else { continue }
                    do {
                        let (tmp, resp) = try await session.download(from: url)
                        if (resp as? HTTPURLResponse)?.statusCode == 200 {
                            downloadedTmp = tmp
                            break
                        }
                        try? FileManager.default.removeItem(at: tmp)
                        lastError = URLError(.badServerResponse)
                    } catch {
                        lastError = error
                    }
                }

                guard let tmp = downloadedTmp else { throw lastError }
                let dst = Self.ddiDir.appendingPathComponent(name)
                try? FileManager.default.removeItem(at: dst)
                try FileManager.default.moveItem(at: tmp, to: dst)
            }
            ddiProgress = "下载完成"
        } catch {
            ddiProgress = "下载失败：\(error.localizedDescription)（如仍连不上，可临时关闭回环 VPN 后重试）"
        }
        vloc_stop()
        started = false
        refreshFiles()
    }

    // MARK: 控制
    func simulate(_ c: CLLocationCoordinate2D) {
        if started && status.isActive {
            _ = vloc_set(c.latitude, c.longitude, convertGCJ02 ? 1 : 0)
            return
        }
        Task {
            status = EngineStatus(phase: "connecting", message: "0/5 正在扫描本机 RPPairing 端口（Bonjour）…")
            let ports = await PortResolver.discoverPorts(manualOverride: manualPort)
            let csv = ports.map(String.init).joined(separator: ",")
            lastPorts = csv
            if ports.isEmpty {
                status = EngineStatus(
                    phase: "error",
                    message: "未扫描到 _remotepairing._tcp 端口：请确认 LocalDevVPN 已连接、开启 Wi-Fi，并在 系统设置→隐私与安全性→本地网络 中允许本 App"
                )
                return
            }
            let r = vloc_start_rp(Self.rpPairingURL.path, host, csv, hasDDI ? Self.ddiDir.path : nil)
            started = (r == 0)
            guard started else {
                status = EngineStatus(phase: "error", message: "启动引擎失败(\(r))")
                return
            }
            _ = vloc_set(c.latitude, c.longitude, convertGCJ02 ? 1 : 0)
            startKeepAlive()
        }
    }

    func stop() {
        _ = vloc_clear()
        vloc_stop()
        started = false
        stopKeepAlive()
        status = EngineStatus(phase: "idle", message: "已停止模拟，恢复真实定位")
        refreshFiles()
    }

    private func poll() {
        guard started, let p = vloc_status_json() else { return }
        defer { vloc_free_string(p) }
        if let s = try? JSONDecoder().decode(EngineStatus.self, from: Data(String(cString: p).utf8)), s != status {
            let wasActive = status.isActive
            status = s
            if !wasActive && s.isActive {
                refreshFiles()
            }
        }
    }

    // MARK: 后台保活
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
