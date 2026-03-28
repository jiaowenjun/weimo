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

            VStack(spacing: 16) {
                ProgressView()
                    .controlSize(.large)

                Text("正在恢复会话…")
                    .font(.title3.weight(.semibold))

                Text("请稍候，我们正在验证已保存的登录状态。")
                    .font(.body)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
            }
            .padding(36)
            .frame(width: 360)
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 28, style: .continuous))
            .overlay {
                RoundedRectangle(cornerRadius: 28, style: .continuous)
                    .strokeBorder(.white.opacity(0.22))
            }
            .shadow(color: .black.opacity(0.12), radius: 24, y: 14)
            .padding(40)
        }
        .frame(minWidth: 820, minHeight: 560)
    }
}

#Preview {
    SessionRestoreView()
}
