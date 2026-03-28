//
//  SidebarTagTreeView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarTagTreeView: View {
    var body: some View {
        Section("标签") {
            OutlineGroup(TagTreeNode.sampleTree, children: \.children) { node in
                Text(node.displayTitle)
                    .foregroundStyle(.primary)
            }
        }
    }
}

#Preview {
    List {
        SidebarTagTreeView()
    }
}
