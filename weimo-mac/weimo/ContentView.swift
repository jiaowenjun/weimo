//
//  ContentView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ContentView: View {
    let sessionStore: SessionStore

    @State private var searchText = ""
    @State private var tapInfoMessage: String?

    var body: some View {
        Group {
            if let currentUser = sessionStore.currentUser {
                ZStack {
                    WindowBackgroundView()
                        .ignoresSafeArea()

                    NavigationSplitView {
                        SidebarView(currentUser: currentUser, onLogout: handleLogout)
                            .navigationSplitViewColumnWidth(min: 200, ideal: 240)
                    } detail: {
                        ReadingCardsView()
                    }
                }
                .toolbar {
                    ToolbarItem(placement: .primaryAction) {
                        Button("新建", systemImage: "plus", action: handleCreate)
                            .help("新建")
                    }
                }
                .searchable(text: $searchText, placement: .toolbar, prompt: "搜索")
            }
        }
        .tapInfoAlert(message: $tapInfoMessage)
    }

    private func handleCreate() {
        tapInfoMessage = """
        控件类型：工具栏按钮
        标题：新建
        """
    }

    private func handleLogout() {
        sessionStore.logout()
    }
}

#Preview {
    ContentView(
        sessionStore: SessionStore(
            configuration: AppConfiguration(
                apiBaseURL: AppConfiguration.defaultAPIBaseURL,
                usesMockAuthentication: true,
                mockUser: CurrentUser(username: "preview-user", nickname: "预览用户")
            )
        )
    )
}
