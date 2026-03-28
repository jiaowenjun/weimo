//
//  SidebarView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarView: View {
    let sessionStore: SessionStore

    @State private var isShowingSettings = false
    @State private var tapInfoMessage: String?

    var body: some View {
        List {
            if let currentUser = sessionStore.currentUser {
                Text(currentUser.displayName)
                    .accessibilityElement()
                    .accessibilityIdentifier("sidebarDisplayName")
                    .accessibilityLabel(currentUser.displayName)
            }

            Section {
                Button(action: handleSelectAllMemos) {
                    SidebarFilterRow(title: "全部笔记", isSelected: sessionStore.selectedTag.isEmpty)
                }
                .buttonStyle(.plain)
                .contentShape(Rectangle())
                .accessibilityValue(sessionStore.selectedTag.isEmpty ? "已选中" : "")
            }

            SidebarTagTreeView(sessionStore: sessionStore)
        }
        .listStyle(.sidebar)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button("设置", systemImage: "gearshape", action: handleShowSettingsInfo)
                    .help("设置")

                Button("登出", systemImage: "rectangle.portrait.and.arrow.right", action: handleLogout)
                    .help("登出")
            }
        }
        .sheet(isPresented: $isShowingSettings) {
            NavigationStack {
                Text("设置")
                    .navigationTitle("设置")
            }
        }
        .tapInfoAlert(message: $tapInfoMessage) {
            Button("打开设置") {
                tapInfoMessage = nil
                isShowingSettings = true
            }

            Button("好", role: .cancel) {
                tapInfoMessage = nil
            }
        }
    }

    private func handleShowSettingsInfo() {
        tapInfoMessage = """
        控件类型：侧栏工具栏按钮
        标题：设置
        """
    }

    private func handleLogout() {
        sessionStore.logout()
    }

    private func handleSelectAllMemos() {
        sessionStore.selectTag("")
    }
}

#Preview {
    SidebarView(
        sessionStore: SessionStore(
            configuration: AppConfiguration(
                apiBaseURL: AppConfiguration.defaultAPIBaseURL,
                usesMockAuthentication: true,
                mockUser: CurrentUser(username: "preview-user", nickname: "预览用户")
            )
        )
    )
}
