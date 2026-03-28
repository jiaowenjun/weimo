//
//  AppRootView.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import SwiftUI

struct AppRootView: View {
    @State private var isLoggedIn = false

    var body: some View {
        Group {
            if isLoggedIn {
                ContentView(onLogout: handleLogout)
            } else {
                LoginView(onLogin: handleLogin)
            }
        }
    }

    private func handleLogin() {
        isLoggedIn = true
    }

    private func handleLogout() {
        isLoggedIn = false
    }
}

#Preview {
    AppRootView()
}
