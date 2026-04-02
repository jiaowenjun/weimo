import SwiftUI

@MainActor
struct AppRootView: View {
    @State private var sessionStore: AppSessionStore
    @State private var preferences: WorkspacePreferences
    private let composition: AppComposition

    init() {
        let config = AppConfiguration()
        let composition: AppComposition
        if config.usesMockAuthentication {
            composition = .mock(user: config.mockUser)
        } else {
            composition = .live(configuration: config)
        }
        self.composition = composition
        _sessionStore = State(initialValue: AppSessionStore(
            tokenStore: composition.tokenStore,
            userService: composition.userService
        ))
        _preferences = State(initialValue: WorkspacePreferences())
    }

    init(composition: AppComposition, sessionStore: AppSessionStore) {
        self.init(
            composition: composition,
            sessionStore: sessionStore,
            preferences: WorkspacePreferences(
                theme: .system,
                composeWithSelectedTag: true,
                showsStatsPanel: true,
                showsDebugDetails: false,
                userDefaults: nil
            )
        )
    }

    init(
        composition: AppComposition,
        sessionStore: AppSessionStore,
        preferences: WorkspacePreferences
    ) {
        self.composition = composition
        _sessionStore = State(initialValue: sessionStore)
        _preferences = State(initialValue: preferences)
    }

    var body: some View {
        Group {
            if shouldShowRestoreProgress {
                SessionRestoreView()
            } else if sessionStore.currentUser != nil {
                WorkspaceRootView(
                    tagService: composition.tagService,
                    memoService: composition.memoService,
                    userService: composition.userService
                )
            } else {
                LoginView(
                    authService: composition.authService,
                    sessionStore: sessionStore
                )
            }
        }
        .environment(sessionStore)
        .environment(preferences)
        .preferredColorScheme(preferences.theme.colorScheme)
        .task {
            await sessionStore.restoreSessionIfNeeded()
        }
    }
}

#Preview {
    AppRootView()
}

private extension AppRootView {
    var shouldShowRestoreProgress: Bool {
        sessionStore.isRestoringSession || !sessionStore.didAttemptRestore
    }
}
