import SwiftUI

@main
struct WeimoMacApp: App {
    @AppStorage(AppStorageKeys.appearancePreference)
    private var appearanceRawValue = AppearancePreference.system.rawValue

    private let environment = AppEnvironment()

    var body: some Scene {
        WindowGroup {
            RootContentView(service: environment.service, sessionStore: environment.sessionStore)
                .environmentObject(environment.sessionStore)
                .preferredColorScheme(
                    AppearancePreference(rawValue: appearanceRawValue)?.colorScheme
                )
                .tint(WeimoTheme.primary)
                .frame(minWidth: 1000, minHeight: 680)
        }
        .windowToolbarStyle(.unifiedCompact(showsTitle: false))

        Settings {
            SettingsView()
        }
    }
}

private struct RootContentView: View {
    @EnvironmentObject private var sessionStore: SessionStore

    let service: any WeimoServicing
    let sessionStoreReference: SessionStore

    init(service: any WeimoServicing, sessionStore: SessionStore) {
        self.service = service
        self.sessionStoreReference = sessionStore
    }

    var body: some View {
        Group {
            if sessionStore.isAuthenticated {
                WorkspaceRootView(service: service, sessionStore: sessionStoreReference)
            } else {
                LoginView(service: service)
            }
        }
    }
}

@MainActor
final class AppEnvironment {
    let sessionStore: SessionStore
    let service: any WeimoServicing

    init() {
        let uiTestConfiguration = UITestConfiguration.current
        let tokenStorage: TokenPersisting

        if uiTestConfiguration.isEnabled {
            tokenStorage = InMemoryTokenStorage(
                token: uiTestConfiguration.startsAuthenticated ? "ui-test-token" : nil
            )
        } else {
            tokenStorage = KeychainTokenStorage()
        }

        let sessionStore = SessionStore(storage: tokenStorage)
        self.sessionStore = sessionStore

        if uiTestConfiguration.isEnabled {
            self.service = MockWeimoService(
                sessionStore: sessionStore,
                startsAuthenticated: uiTestConfiguration.startsAuthenticated,
                memoCount: uiTestConfiguration.mockMemoCount ?? 12
            )
        } else {
            self.service = WeimoAPI(sessionStore: sessionStore)
        }
    }
}

private struct UITestConfiguration {
    let isEnabled: Bool
    let startsAuthenticated: Bool
    let mockMemoCount: Int?

    static var current: UITestConfiguration {
        let arguments = ProcessInfo.processInfo.arguments
        return UITestConfiguration(
            isEnabled: arguments.contains("--uitesting"),
            startsAuthenticated: arguments.contains("--ui-authenticated"),
            mockMemoCount: arguments
                .first(where: { $0.hasPrefix("--ui-memo-count=") })
                .flatMap { argument in
                    Int(argument.split(separator: "=", maxSplits: 1).last.map(String.init) ?? "")
                }
        )
    }
}
