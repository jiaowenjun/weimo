//
//  SidebarTagTreeView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarTagTreeView: View {
    let sessionStore: SessionStore

    var body: some View {
        Section("标签") {
            if sessionStore.isLoadingTagTree {
                ProgressView("加载标签中…")
                    .foregroundStyle(.secondary)
            } else if let tagTreeError = sessionStore.tagTreeError {
                Text(tagTreeError)
                    .foregroundStyle(.red)
                    .fixedSize(horizontal: false, vertical: true)

                Button("重试", action: reloadTagTree)
            } else if sessionStore.tagTreeRoots.isEmpty {
                Text("暂无标签")
                    .foregroundStyle(.secondary)
            } else {
                OutlineGroup(sessionStore.tagTreeRoots, children: \.children) { node in
                    Button(action: { handleTagSelection(node.path) }) {
                        SidebarFilterRow(title: node.displayTitle, isSelected: node.path == sessionStore.selectedTag)
                    }
                    .buttonStyle(.plain)
                    .contentShape(Rectangle())
                    .accessibilityValue(node.path == sessionStore.selectedTag ? "已选中" : "")
                }
            }
        }
    }

    private func reloadTagTree() {
        Task {
            await sessionStore.loadTagTree()
        }
    }

    private func handleTagSelection(_ path: String) {
        sessionStore.selectTag(path)
    }
}

#Preview {
    List {
        SidebarTagTreeView(sessionStore: SessionStore(
            configuration: AppConfiguration(
                apiBaseURL: AppConfiguration.defaultAPIBaseURL,
                usesMockAuthentication: true,
                mockUser: CurrentUser(username: "preview-user", nickname: "预览用户")
            )
        ))
    }
}
