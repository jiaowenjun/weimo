//
//  ContentView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ContentView: View {
    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            NavigationSplitView {
                Color.clear
                    .navigationSplitViewColumnWidth(min: 180, ideal: 200)
            } detail: {
                ReadingCardsView()
            }
        }
    }
}

#Preview {
    ContentView()
}
