import SwiftUI

@main
struct VLocApp: App {
    @StateObject private var engine = Engine.shared

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(engine)
                // 支持从“文件”/AirDrop 直接用本 App 打开配对文件
                .onOpenURL { url in try? engine.importPairing(from: url) }
        }
    }
}
