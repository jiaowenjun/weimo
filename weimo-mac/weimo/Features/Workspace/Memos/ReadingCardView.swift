//
//  ReadingCardView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import AppKit
import MarkdownView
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

            MarkdownView(text)
                .font(.body)
                .textSelection(.enabled)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(28)
        .background {
            RoundedRectangle(cornerRadius: 28)
                .fill(Color(nsColor: .textBackgroundColor))
                .strokeBorder(Color(nsColor: .separatorColor), lineWidth: 1)
        }
    }
}

#Preview("Light") {
    ReadingCardView(
        text: """
        ## 读书笔记

        **武侠**是失败者的艺术，*江湖*是失败者的栖居所。行内 `代码` 与 [链接示例](https://example.com)。

        ~~删除线~~ 与纯文本混排。

        - 第一点：结构清晰
        - 第二点：语言精炼
        - 第三点：意境深远

        > 学古汉语须一个字一个字地学，每个字都是一个小宇宙。

        ```swift
        let greeting = "你好，世界"
        print(greeting)
        ```
        """,
        timestamp: Calendar.current.date(
            from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
        ) ?? .now
    )
    .padding()
    .frame(maxWidth: 760)
    .preferredColorScheme(.light)
}

#Preview("Dark") {
    ReadingCardView(
        text: """
        ## 读书笔记

        **武侠**是失败者的艺术，*江湖*是失败者的栖居所。行内 `代码` 与 [链接示例](https://example.com)。

        ~~删除线~~ 与纯文本混排。

        - 第一点：结构清晰
        - 第二点：语言精炼
        - 第三点：意境深远

        > 学古汉语须一个字一个字地学，每个字都是一个小宇宙。

        ```swift
        let greeting = "你好，世界"
        print(greeting)
        ```
        """,
        timestamp: Calendar.current.date(
            from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
        ) ?? .now
    )
    .padding()
    .frame(maxWidth: 760)
    .preferredColorScheme(.dark)
}
