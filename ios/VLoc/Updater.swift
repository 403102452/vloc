import Foundation
import UIKit

/// 远端可用更新信息
struct ReleaseUpdate: Equatable {
    let version: String
    let notes: String
    let ipaURL: String
    let releasePageURL: String
}

/// 端内免电脑无线更新管理器（双通道高可用检测 + SideStore / Feather / AltStore 一键唤起覆盖升级）
@MainActor
final class AppUpdater: ObservableObject {
    static let shared = AppUpdater()

    static let sourceJSONURL = "https://raw.githubusercontent.com/FCharles-Wy/vloc/main/source.json"
    static let githubLatestAPI = "https://api.github.com/repos/FCharles-Wy/vloc/releases/latest"
    static let fallbackIPAURL = "https://github.com/FCharles-Wy/vloc/releases/latest/download/VLoc.ipa"
    static let releasesPageURL = "https://github.com/FCharles-Wy/vloc/releases/latest"

    @Published var availableUpdate: ReleaseUpdate?
    @Published var isChecking = false
    @Published var checkMessage: String?
    @Published var dismissedVersion: String?

    private var didAutoCheck = false

    var currentVersion: String {
        (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String) ?? "0.1.0"
    }

    var currentBuild: String {
        (Bundle.main.infoDictionary?["CFBundleVersion"] as? String) ?? "1"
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
        if manual { checkMessage = "正在检查新版本…" }
        defer { isChecking = false }

        // 优先读取静态 source.json（无 API 速率限制），失败则回退 GitHub Releases API
        var fetched = await fetchFromSourceJSON()
        if fetched == nil {
            fetched = await fetchFromGitHubAPI()
        }

        guard let candidate = fetched else {
            if manual {
                checkMessage = "暂无法连接更新源，请检查网络或直接打开 Releases 下载"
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
                checkMessage = "当前已是最新版本 (v\(currentVersion))"
            }
        }
    }

    // MARK: - 一键无线更新与添加软件源（无需连接电脑，覆盖安装自动保留沙箱配对文件与 DDI）

    func installViaSideStore() {
        let ipa = availableUpdate?.ipaURL ?? Self.fallbackIPAURL
        openScheme("sidestore://install?url=\(Self.encode(ipa))", fallbackURL: ipa)
    }

    func installViaFeather() {
        let ipa = availableUpdate?.ipaURL ?? Self.fallbackIPAURL
        openScheme("feather://install?url=\(Self.encode(ipa))", fallbackURL: ipa)
    }

    func installViaAltStore() {
        let ipa = availableUpdate?.ipaURL ?? Self.fallbackIPAURL
        openScheme("altstore://install?url=\(Self.encode(ipa))", fallbackURL: ipa)
    }

    func downloadIPADirectly() {
        let ipa = availableUpdate?.ipaURL ?? Self.fallbackIPAURL
        if let url = URL(string: ipa) {
            UIApplication.shared.open(url)
        }
    }

    func addSourceToSideStore() {
        openScheme(
            "sidestore://source?url=\(Self.encode(Self.sourceJSONURL))",
            fallbackCopy: Self.sourceJSONURL
        )
    }

    func addSourceToAltStore() {
        openScheme(
            "altstore://source?url=\(Self.encode(Self.sourceJSONURL))",
            fallbackCopy: Self.sourceJSONURL
        )
    }

    func copySourceURL() {
        UIPasteboard.general.string = Self.sourceJSONURL
        checkMessage = "已复制软件源链接，可粘贴至 SideStore / Feather / ESign"
    }

    // MARK: - 内部请求与版本比对

    private func openScheme(_ raw: String, fallbackURL: String? = nil, fallbackCopy: String? = nil) {
        guard let url = URL(string: raw) else { return }
        UIApplication.shared.open(url, options: [:]) { [weak self] ok in
            guard !ok else { return }
            Task { @MainActor in
                if let fb = fallbackURL, let fbURL = URL(string: fb) {
                    self?.checkMessage = "未检测到对应签名器，已转为浏览器直接下载 IPA"
                    UIApplication.shared.open(fbURL)
                } else if let copy = fallbackCopy {
                    UIPasteboard.general.string = copy
                    self?.checkMessage = "未检测到对应签名器，已自动复制软件源链接到剪贴板"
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
        guard let url = URL(string: Self.sourceJSONURL + "?t=\(Int(Date().timeIntervalSince1970 / 300))") else {
            return nil
        }
        var req = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 8)
        req.setValue("VLoc/\(currentVersion)", forHTTPHeaderField: "User-Agent")
        guard let (data, resp) = try? await URLSession.shared.data(for: req),
              (resp as? HTTPURLResponse)?.statusCode == 200,
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let apps = root["apps"] as? [[String: Any]],
              let app = apps.first
        else { return nil }

        if let versions = app["versions"] as? [[String: Any]], let latest = versions.first,
           let ver = latest["version"] as? String {
            let notes = (latest["localizedDescription"] as? String) ?? ""
            let dl = (latest["downloadURL"] as? String) ?? Self.fallbackIPAURL
            return ReleaseUpdate(version: Self.cleanTag(ver), notes: notes, ipaURL: dl, releasePageURL: Self.releasesPageURL)
        }
        if let ver = app["version"] as? String {
            let notes = (app["versionDescription"] as? String) ?? ""
            let dl = (app["downloadURL"] as? String) ?? Self.fallbackIPAURL
            return ReleaseUpdate(version: Self.cleanTag(ver), notes: notes, ipaURL: dl, releasePageURL: Self.releasesPageURL)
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
              let tag = json["tag_name"] as? String
        else { return nil }

        let notes = (json["body"] as? String) ?? ""
        let page = (json["html_url"] as? String) ?? Self.releasesPageURL
        var ipa = Self.fallbackIPAURL
        if let assets = json["assets"] as? [[String: Any]] {
            for a in assets {
                if let name = a["name"] as? String, name.lowercased().hasSuffix(".ipa"),
                   let dl = a["browser_download_url"] as? String {
                    ipa = dl
                    break
                }
            }
        }
        return ReleaseUpdate(version: Self.cleanTag(tag), notes: notes, ipaURL: ipa, releasePageURL: page)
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
