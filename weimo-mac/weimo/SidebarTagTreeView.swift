//
//  SidebarTagTreeView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarTagTreeView: View {
    @State private var isShowingSettings = false
    private let displayName = "张三"

    var body: some View {
        List {
            Text(displayName)

            Section("标签") {
                OutlineGroup(TagTreeNode.sampleTree, children: \.children) { node in
                    Text(node.displayTitle)
                        .foregroundStyle(.primary)
                }
            }
        }
        .listStyle(.sidebar)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("设置", systemImage: "gearshape", action: handleOpenSettings)
                    .labelStyle(.iconOnly)
                    .help("设置")
                    .buttonStyle(.glass)
                    .buttonBorderShape(.circle)
            }
        }
        .sheet(isPresented: $isShowingSettings) {
            NavigationStack {
                Text("设置")
                    .navigationTitle("设置")
            }
        }
    }

    private func handleOpenSettings() {
        isShowingSettings = true
    }
}

#Preview {
    SidebarTagTreeView()
}
