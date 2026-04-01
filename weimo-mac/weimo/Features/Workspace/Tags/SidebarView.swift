import SwiftUI

struct SidebarView: View {
    let store: TagSidebarStore

    @Environment(AppSessionStore.self) private var sessionStore
    @State private var isShowingSettings = false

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
                    SidebarFilterRow(title: "全部笔记", isSelected: store.selectedTag.isEmpty)
                }
                .buttonStyle(.plain)
                .accessibilityValue(store.selectedTag.isEmpty ? "已选中" : "")
            }

            SidebarTagTreeView(store: store)
        }
        .listStyle(.sidebar)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button("设置", systemImage: "gearshape", action: handleShowSettings)
                    .help("设置")

                Button("登出", systemImage: "rectangle.portrait.and.arrow.right", action: handleLogout)
                    .help("登出")
            }
        }
        .sheet(isPresented: $isShowingSettings) {
            WorkspaceSettingsView()
        }
    }

    private func handleShowSettings() {
        isShowingSettings = true
    }

    private func handleLogout() {
        Task {
            await sessionStore.logout()
        }
    }

    private func handleSelectAllMemos() {
        store.selectTag("")
    }
}

#Preview {
    let composition = AppComposition.mock()
    SidebarView(store: TagSidebarStore(tagService: composition.tagService))
        .environment(AppSessionStore(currentUser: CurrentUser(username: "preview-user", nickname: "预览用户")))
}
