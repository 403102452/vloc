import Foundation
import Network

/// 通过 Bonjour (_remotepairing._tcp) 发现本机 iOS 17.4~27+ RemotePairing 动态端口。
enum PortResolver {
    static func discoverPorts(manualOverride: String = "", timeout: TimeInterval = 3.0) async -> [UInt16] {
        let trimmed = manualOverride.trimmingCharacters(in: .whitespacesAndNewlines)
        if let p = UInt16(trimmed), p != 0 {
            return [p]
        }

        return await withCheckedContinuation { cont in
            let queue = DispatchQueue(label: "com.vloc.bonjour")
            let browser = NWBrowser(for: .bonjour(type: "_remotepairing._tcp", domain: nil), using: .tcp)
            var ports = Set<UInt16>()
            var connections: [NWConnection] = []
            var finished = false
            var graceScheduled = false

            func finish() {
                guard !finished else { return }
                finished = true
                browser.cancel()
                connections.forEach { $0.cancel() }
                connections.removeAll()
                cont.resume(returning: Array(ports).sorted())
            }

            func record(port: UInt16) {
                guard port != 0 else { return }
                ports.insert(port)
                if !graceScheduled {
                    graceScheduled = true
                    queue.asyncAfter(deadline: .now() + 0.5) { finish() }
                }
            }

            browser.browseResultsChangedHandler = { results, _ in
                guard !finished else { return }
                for item in results {
                    let conn = NWConnection(to: item.endpoint, using: .tcp)
                    connections.append(conn)
                    let inspect: (NWPath) -> Void = { path in
                        if case .hostPort(_, let port) = path.remoteEndpoint, port.rawValue != 0 {
                            record(port: port.rawValue)
                            conn.cancel()
                        }
                    }
                    conn.pathUpdateHandler = inspect
                    conn.stateUpdateHandler = { state in
                        if case .ready = state, let path = conn.currentPath {
                            inspect(path)
                        }
                    }
                    conn.start(queue: queue)
                }
            }

            browser.stateUpdateHandler = { state in
                if case .failed = state { finish() }
            }

            browser.start(queue: queue)
            queue.asyncAfter(deadline: .now() + timeout) { finish() }
        }
    }
}
