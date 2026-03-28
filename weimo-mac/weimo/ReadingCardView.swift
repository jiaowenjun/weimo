//
//  ReadingCardView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ReadingCardView: View {
    let text: String
    let timestamp: Date?

    private static let chineseTimestampFormat = Date.FormatStyle()
        .year()
        .month(.wide)
        .day()
        .hour()
        .minute()
        .locale(Locale(identifier: "zh_Hans_CN"))

    private var formattedTimestamp: String? {
        timestamp?.formatted(Self.chineseTimestampFormat)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let formattedTimestamp {
                Text(verbatim: formattedTimestamp)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            Text(text)
                .font(.body)
                .foregroundStyle(.primary)
                .multilineTextAlignment(.leading)
                .lineSpacing(8)
                .textSelection(.enabled)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(28)
        .glassEffect(
            .regular.tint(.white.opacity(0.08)),
            in: .rect(cornerRadius: 28)
        )
    }
}

#Preview {
    ReadingCardView(
        text: "武侠是失败者的艺术，江湖是失败者的栖居所。",
        timestamp: Calendar.current.date(
            from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
        ) ?? .now
    )
    .padding()
}
