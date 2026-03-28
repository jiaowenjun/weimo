//
//  SidebarView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct SidebarView: View {
    @State private var isShowingSettings = false
    @State private var tapInfoMessage: String?
    private let displayName = "张三"

    var body: some View {
        List {
            Text(displayName)
            SidebarTagTreeView()
        }
        .listStyle(.sidebar)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("设置", systemImage: "gearshape", action: handleShowSettingsInfo)
                    .help("设置")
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
}

#Preview {
    SidebarView()
}
