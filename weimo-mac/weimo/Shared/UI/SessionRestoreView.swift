//
//  SessionRestoreView.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import SwiftUI

struct SessionRestoreView: View {
    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            VStack(spacing: 14) {
                ProgressView()
                    .controlSize(.large)

                Text("正在恢复会话")
                    .font(.title3)
                    .bold()
                    .accessibilityIdentifier("restoreSessionTitle")

                Text("正在验证已保存的登录状态。")
                    .font(.callout)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
            }
            .padding(28)
            .frame(width: 332)
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 24))
            .overlay {
                RoundedRectangle(cornerRadius: 24)
                    .strokeBorder(.quaternary, lineWidth: 1)
            }
            .shadow(color: .black.opacity(0.08), radius: 18, y: 10)
            .padding(40)
            .accessibilityIdentifier("restoreSessionPanel")
        }
        .frame(minWidth: 820, minHeight: 560)
    }
}

#Preview {
    SessionRestoreView()
}
