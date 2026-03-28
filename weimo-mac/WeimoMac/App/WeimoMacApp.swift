import SwiftUI

@main
struct WeimoMacApp: App {
    var body: some Scene {
        WindowGroup {
            WorkspaceRootView()
                .frame(minWidth: 1000, minHeight: 680)
        }
        .windowToolbarStyle(.unifiedCompact(showsTitle: false))
    }
}
