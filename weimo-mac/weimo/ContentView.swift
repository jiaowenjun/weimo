//
//  ContentView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ContentView: View {
    let onLogout: () -> Void

    @State private var searchText = ""
    @State private var tapInfoMessage: String?

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            NavigationSplitView {
                SidebarView(onLogout: onLogout)
                    .navigationSplitViewColumnWidth(min: 180, ideal: 220)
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
        .tapInfoAlert(message: $tapInfoMessage)
    }

    private func handleCreate() {
        tapInfoMessage = """
        控件类型：工具栏按钮
        标题：新建
        """
    }
}

#Preview {
    ContentView(onLogout: {})
}
