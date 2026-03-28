//
//  SidebarTagTreeView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarTagTreeView: View {
    @State private var tapInfoMessage: String?

    var body: some View {
        Section("标签") {
            OutlineGroup(TagTreeNode.sampleTree, children: \.children) { node in
                Text(node.displayTitle)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .foregroundStyle(.primary)
                    .overlay {
                        Color.clear
                            .contentShape(Rectangle())
                            .onTapGesture {
                                showTapInfo(for: node)
                            }
                            .accessibilityHidden(true)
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
}

#Preview {
    List {
        SidebarTagTreeView()
    }
}
