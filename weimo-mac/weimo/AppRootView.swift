//
//  AppRootView.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import SwiftUI

struct AppRootView: View {
    @State private var sessionStore = SessionStore()

    var body: some View {
        Group {
            if shouldShowRestoreProgress {
                SessionRestoreView()
            } else if sessionStore.currentUser != nil {
                ContentView(sessionStore: sessionStore)
            } else {
                LoginView(sessionStore: sessionStore)
            }
        }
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
