//
//  WindowBackgroundView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct WindowBackgroundView: View {
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let isDarkMode = colorScheme == .dark

        GeometryReader { proxy in
            ZStack {
                LinearGradient(
                    colors: [
                        isDarkMode
                            ? Color(red: 0.07, green: 0.08, blue: 0.11)
                            : Color(red: 0.98, green: 0.97, blue: 0.95),
                        isDarkMode
                            ? Color(red: 0.10, green: 0.13, blue: 0.18)
                            : Color(red: 0.94, green: 0.97, blue: 0.99)
                    ],
                    startPoint: .topLeading,
                    endPoint: .bottomTrailing
                )

                Circle()
                    .fill(
                        RadialGradient(
                            colors: [
                                isDarkMode
                                    ? Color(red: 0.58, green: 0.31, blue: 0.70, opacity: 0.34)
                                    : Color(red: 1.0, green: 0.82, blue: 0.92, opacity: 0.72),
                                Color.clear
                            ],
                            center: .center,
                            startRadius: 24,
                            endRadius: proxy.size.width * 0.44
                        )
                    )
                    .frame(
                        width: proxy.size.width * 0.82,
                        height: proxy.size.height * 0.9
                    )
                    .blur(radius: 90)
                    .offset(
                        x: -proxy.size.width * 0.24,
                        y: proxy.size.height * 0.2
                    )

                Circle()
                    .fill(
                        RadialGradient(
                            colors: [
                                isDarkMode
                                    ? Color(red: 0.28, green: 0.56, blue: 0.86, opacity: 0.38)
                                    : Color(red: 0.67, green: 0.86, blue: 1.0, opacity: 0.78),
                                Color.clear
                            ],
                            center: .center,
                            startRadius: 28,
                            endRadius: proxy.size.width * 0.46
                        )
                    )
                    .frame(
                        width: proxy.size.width * 0.86,
                        height: proxy.size.height * 0.92
                    )
                    .blur(radius: 100)
                    .offset(
                        x: -proxy.size.width * 0.18,
                        y: proxy.size.height * 0.38
                    )

                Circle()
                    .fill(
                        RadialGradient(
                            colors: [
                                isDarkMode
                                    ? Color(red: 0.34, green: 0.52, blue: 0.43, opacity: 0.28)
                                    : Color(red: 0.82, green: 0.95, blue: 0.72, opacity: 0.6),
                                Color.clear
                            ],
                            center: .center,
                            startRadius: 24,
                            endRadius: proxy.size.width * 0.4
                        )
                    )
                    .frame(
                        width: proxy.size.width * 0.72,
                        height: proxy.size.height * 0.72
                    )
                    .blur(radius: 88)
                    .offset(
                        x: proxy.size.width * 0.24,
                        y: -proxy.size.height * 0.18
                    )

                Circle()
                    .fill(
                        RadialGradient(
                            colors: [
                                isDarkMode
                                    ? Color(red: 0.76, green: 0.58, blue: 0.30, opacity: 0.18)
                                    : Color(red: 0.99, green: 0.91, blue: 0.69, opacity: 0.36),
                                Color.clear
                            ],
                            center: .center,
                            startRadius: 18,
                            endRadius: proxy.size.width * 0.3
                        )
                    )
                    .frame(
                        width: proxy.size.width * 0.56,
                        height: proxy.size.height * 0.6
                    )
                    .blur(radius: 72)
                    .offset(
                        x: proxy.size.width * 0.18,
                        y: proxy.size.height * 0.22
                    )

                LinearGradient(
                    colors: [
                        isDarkMode
                            ? Color.white.opacity(0.05)
                            : Color.white.opacity(0.28),
                        Color.clear,
                        isDarkMode
                            ? Color.black.opacity(0.16)
                            : Color.white.opacity(0.14)
                    ],
                    startPoint: .topLeading,
                    endPoint: .bottomTrailing
                )

                Rectangle()
                    .fill(
                        isDarkMode
                            ? AnyShapeStyle(.regularMaterial.opacity(0.12))
                            : AnyShapeStyle(.thinMaterial.opacity(0.18))
                    )

                if isDarkMode {
                    LinearGradient(
                        colors: [
                            Color.black.opacity(0.10),
                            Color.clear,
                            Color.black.opacity(0.28)
                        ],
                        startPoint: .top,
                        endPoint: .bottom
                    )
                }
            }
            .compositingGroup()
        }
        .allowsHitTesting(false)
    }
}

#Preview {
    WindowBackgroundView()
        .frame(width: 1200, height: 800)
}
