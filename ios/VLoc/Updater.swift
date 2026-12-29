import Foundation
import UIKit

/// 远端可用更新信息
struct ReleaseUpdate: Equatable {
    let version: String
    let notes: String
    let ipaURL: String
}

/// 端内极简无线更新管理器：
/// - 启动静默检测（支持国内镜像自动回退，仅识别真实包含 .ipa 的有效版本）；
/// - 避开 SideStore `sidestore://install?url=...VLoc.ipa` 的 Bundle ID 校验 Bug，
///   改用 SideStore 软件源 (`sidestore://source?url=...`) + 直达 SideStore (`sidestore://`) 一键覆盖升级。
@MainActor
final class AppUpdater: ObservableObject {
    static let shared = AppUpdater()

    static let sourceJSONURL = "https://raw.githubusercontent.com/FCharles-Wy/vloc/main/source.json"
    static let sourceJSONMirrors = [
        "https://ghfast.top/" + sourceJSONURL,
        sourceJSONURL
    ]
    static let githubLatestAPI = "https://api.github.com/repos/FCharles-Wy/vloc/releases/latest"
    static let fallbackIPAURL = "https://github.com/FCharles-Wy/vloc/releases/latest/download/VLoc.ipa"

    @Published var availableUpdate: ReleaseUpdate?
    @Published var isChecking = false
    @Published var checkMessage: String?
    @Published var dismissedVersion: String?

    private var didAutoCheck = false

    var currentVersion: String {
        (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String) ?? "0.1.5"
    }

    var shouldShowBanner: Bool {
        guard let u = availableUpdate else { return false }
        return dismissedVersion != u.version
    }

    func dismissBanner() {
        dismissedVersion = availableUpdate?.version
    }

    func checkOnLaunch() async {
        guard !didAutoCheck else { return }
        didAutoCheck = true
        try? await Task.sleep(nanoseconds: 1_200_000_000)
        await checkForUpdates(manual: false)
    }

    func checkForUpdates(manual: Bool = true) async {
        guard !isChecking else { return }
        isChecking = true
        if manual { checkMessage = "正在检查更新…" }
        defer { isChecking = false }

        var fetched = await fetchFromSourceJSON()
        if fetched == nil {
            fetched = await fetchFromGitHubAPI()
        }

        guard let candidate = fetched else {
            if manual {
                checkMessage = "暂时无法连接更新服务，请稍后再试"
            }
            return
        }

        if Self.isNewer(remote: candidate.version, current: currentVersion) {
            availableUpdate = candidate
            if dismissedVersion == candidate.version && manual {
                dismissedVersion = nil
            }
            checkMessage = "发现新版本 v\(candidate.version)"
        } else {
            availableUpdate = nil
            if manual {
                checkMessage = "当前已是最新版本 v\(currentVersion)"
            }
        }
    }

    /// 打开 SideStore 进行一键源内覆盖更新（避开 `sidestore://install?url=` 的 Bundle ID 校验 Bug）
    func openSideStoreForUpdate() {
        let ipa = availableUpdate?.ipaURL ?? Self.fallbackIPAURL
        openScheme("sidestore://", fallbackURL: ipa)
    }

    /// 一键订阅 SideStore 自动更新源（首次操作一次即可，后续在 SideStore 顶部直接点 Update）
    func subscribeAutoUpdate() {
        openScheme(
            "sidestore://source?url=\(Self.encode(Self.sourceJSONURL))",
            fallbackCopy: Self.sourceJSONURL
        )
    }

    /// 浏览器直接下载最新 IPA（用于非 SideStore 或手动导入签名工具）
    func downloadIPAInBrowser() {
        let ipa = availableUpdate?.ipaURL ?? Self.fallbackIPAURL
        guard let url = URL(string: ipa) else { return }
        UIApplication.shared.open(url)
    }

    // MARK: - 内部请求与版本校验

    private func openScheme(_ raw: String, fallbackURL: String? = nil, fallbackCopy: String? = nil) {
        guard let url = URL(string: raw) else { return }
        UIApplication.shared.open(url, options: [:]) { [weak self] ok in
            guard !ok else { return }
            Task { @MainActor in
                if let fb = fallbackURL, let fbURL = URL(string: fb) {
                    self?.checkMessage = "未检测到 SideStore，已转为浏览器下载 VLoc.ipa"
                    UIApplication.shared.open(fbURL)
                } else if let copy = fallbackCopy {
                    UIPasteboard.general.string = copy
                    self?.checkMessage = "已复制更新源链接，可粘贴到签名工具"
                }
            }
        }
    }

    private static func encode(_ s: String) -> String {
        var allowed = CharacterSet.alphanumerics
        allowed.insert(charactersIn: "-._~")
        return s.addingPercentEncoding(withAllowedCharacters: allowed) ?? s
    }

    private func fetchFromSourceJSON() async -> ReleaseUpdate? {
        let stamp = Int(Date().timeIntervalSince1970 / 300)
        for base in Self.sourceJSONMirrors {
            guard let url = URL(string: base + "?t=\(stamp)") else { continue }
            var req = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 8)
            req.setValue("VLoc/\(currentVersion)", forHTTPHeaderField: "User-Agent")
            guard let (data, resp) = try? await URLSession.shared.data(for: req),
                  (resp as? HTTPURLResponse)?.statusCode == 200,
                  let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let apps = root["apps"] as? [[String: Any]],
                  let app = apps.first
            else { continue }

            if let versions = app["versions"] as? [[String: Any]], let latest = versions.first,
               let ver = latest["version"] as? String,
               let dl = latest["downloadURL"] as? String,
               dl.lowercased().hasSuffix(".ipa") {
                let notes = (latest["localizedDescription"] as? String) ?? ""
                return ReleaseUpdate(version: Self.cleanTag(ver), notes: notes, ipaURL: dl)
            }
            if let ver = app["version"] as? String,
               let dl = app["downloadURL"] as? String,
               dl.lowercased().hasSuffix(".ipa") {
                let notes = (app["versionDescription"] as? String) ?? ""
                return ReleaseUpdate(version: Self.cleanTag(ver), notes: notes, ipaURL: dl)
            }
        }
        return nil
    }

    private func fetchFromGitHubAPI() async -> ReleaseUpdate? {
        guard let url = URL(string: Self.githubLatestAPI) else { return nil }
        var req = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 8)
        req.setValue("application/vnd.github+json", forHTTPHeaderField: "Accept")
        req.setValue("VLoc/\(currentVersion)", forHTTPHeaderField: "User-Agent")
        guard let (data, resp) = try? await URLSession.shared.data(for: req),
              (resp as? HTTPURLResponse)?.statusCode == 200,
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let tag = json["tag_name"] as? String,
              let assets = json["assets"] as? [[String: Any]]
        else { return nil }

        var matchedIPA: String?
        for a in assets {
            if let name = a["name"] as? String, name.lowercased().hasSuffix(".ipa"),
               let dl = a["browser_download_url"] as? String {
                matchedIPA = dl
                break
            }
        }
        guard let ipa = matchedIPA else { return nil }
        let notes = (json["body"] as? String) ?? ""
        return ReleaseUpdate(version: Self.cleanTag(tag), notes: notes, ipaURL: ipa)
    }

    static func cleanTag(_ raw: String) -> String {
        let t = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if t.hasPrefix("v") || t.hasPrefix("V") {
            return String(t.dropFirst())
        }
        return t
    }

    static func isNewer(remote: String, current: String) -> Bool {
        let rParts = cleanTag(remote).split(separator: "-")[0].split(separator: ".").map { Int($0) ?? 0 }
        let cParts = cleanTag(current).split(separator: "-")[0].split(separator: ".").map { Int($0) ?? 0 }
        let count = max(rParts.count, cParts.count)
        for i in 0..<count {
            let rv = i < rParts.count ? rParts[i] : 0
            let cv = i < cParts.count ? cParts[i] : 0
            if rv != cv { return rv > cv }
        }
        return false
    }
}
