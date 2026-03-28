//
//  ReadingCardView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ReadingCardView: View {
    let text: String

    var body: some View {
        Text(text)
            .font(.body)
            .foregroundStyle(.primary)
            .multilineTextAlignment(.leading)
            .lineSpacing(8)
            .textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(28)
            .glassEffect(
                .regular.tint(.white.opacity(0.08)),
                in: .rect(cornerRadius: 28)
            )
    }
}

#Preview {
    ReadingCardView(text: "武侠是失败者的艺术，江湖是失败者的栖居所。")
        .padding()
}
