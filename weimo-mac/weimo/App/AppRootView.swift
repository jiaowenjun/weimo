import SwiftUI

struct AppRootView: View {
    @State private var sessionStore: AppSessionStore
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
    }

    init(composition: AppComposition, sessionStore: AppSessionStore) {
        self.composition = composition
        _sessionStore = State(initialValue: sessionStore)
    }

    var body: some View {
        Group {
            if shouldShowRestoreProgress {
                SessionRestoreView()
            } else if sessionStore.currentUser != nil {
                WorkspaceRootView(
                    tagService: composition.tagService,
                    memoService: composition.memoService
                )
            } else {
                LoginView(
                    authService: composition.authService,
                    sessionStore: sessionStore
                )
            }
        }
        .environment(sessionStore)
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
