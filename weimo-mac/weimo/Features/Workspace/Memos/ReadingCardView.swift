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
                .markdownMathRenderingEnabled()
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

private enum ReadingCardPreviewSamples {
    /// 覆盖 MarkdownView 常用的行内语法与块级语法，便于在 Preview 中核对渲染。
    static let markdownSyntaxShowcase = """
    # 标题层级

    ## 二级标题

    ### 三级标题

    **粗体**、*斜体*、~~删除线~~、`行内代码`、[链接](https://example.com)。

    ---

    ## 列表

    有序：

    1. 起笔立意
    2. 铺陈展开
       - 子项：细节
       - 子项：节奏

    无序：

    - 留白
    - 收束
    - 回看

    ## 引用与代码

    > 引用块：把一句话从正文里抬出来，让读者慢半拍。

    围栏代码块（语法高亮由库提供）：

    ```swift
    struct Note: Identifiable {
        let id: Int
        var content: String
    }
    ```

    ## 表格（GFM）

    | 手法 | 作用 |
    | --- | --- |
    | 白描 | 少形容，多动作 |
    | 闲笔 | 透气，养气 |

    ## 数学公式

    行内公式：质能关系 $E = mc^2$，求根公式 $x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}$。

    块级公式：

    $$
    \\int_{-\\infty}^{\\infty} e^{-x^2} \\, dx = \\sqrt{\\pi}
    $$
    """
}

#Preview("Light") {
    ReadingCardView(
        text: ReadingCardPreviewSamples.markdownSyntaxShowcase,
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
        text: ReadingCardPreviewSamples.markdownSyntaxShowcase,
        timestamp: Calendar.current.date(
            from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
        ) ?? .now
    )
    .padding()
    .frame(maxWidth: 760)
    .preferredColorScheme(.dark)
}
