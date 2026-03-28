//
//  ContentView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ContentView: View {

    var body: some View {
        NavigationSplitView {
            Color.clear
            .navigationSplitViewColumnWidth(min: 180, ideal: 200)
        } detail: {
            ContentUnavailableView {
                Label("No Features Yet", systemImage: "square.dashed")
            } description: {
                Text("This app shell is intentionally blank for future work.")
            }
        }
    }
}

#Preview {
    ContentView()
}
