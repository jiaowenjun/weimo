//
//  ContentView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ContentView: View {
    @State private var searchText = ""

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            NavigationSplitView {
                SidebarTagTreeView()
                    .navigationSplitViewColumnWidth(min: 180, ideal: 220)
            } detail: {
                ReadingCardsView()
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("新建", systemImage: "plus", action: handleCreate)
                    .labelStyle(.iconOnly)
                    .help("新建")
                    .buttonStyle(.glass)
                    .buttonBorderShape(.circle)
            }
        }
        .searchable(text: $searchText, placement: .toolbar, prompt: "搜索")
    }

    private func handleCreate() {
    }
}

#Preview {
    ContentView()
}
