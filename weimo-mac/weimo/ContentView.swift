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
            ReadingCardsView()
                .background {
                    LinearGradient(
                        colors: [
                            Color.accentColor.opacity(0.18),
                            Color.indigo.opacity(0.08),
                            Color.clear
                        ],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    )

                    Rectangle()
                        .fill(.regularMaterial.opacity(0.45))
                }
        }
    }
}

#Preview {
    ContentView()
}
