//
//  SidebarTagTreeView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarTagTreeView: View {
    let sessionStore: SessionStore

    @State private var tapInfoMessage: String?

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
                    Button(action: { showTapInfo(for: node) }) {
                        Text(node.displayTitle)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .foregroundStyle(.primary)
                    }
                    .buttonStyle(.plain)
                    .contentShape(Rectangle())
                }
            }
        }
        .tapInfoAlert(message: $tapInfoMessage)
    }

    private func showTapInfo(for node: TagTreeNode) {
        tapInfoMessage = """
        控件类型：标签树节点
        路径：\(node.path)
        标题：\(node.displayTitle)
        """
    }

    private func reloadTagTree() {
        Task {
            await sessionStore.loadTagTree()
        }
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
