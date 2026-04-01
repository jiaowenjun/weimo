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
    let memo: ReadingMemo
    var isDeleting = false
    var onEdit: (() -> Void)?
    var onDelete: (() -> Void)?

    private var formattedTimestamp: String? {
        memo.updatedAt.formatted(MemoChineseDateFormat.timestamp)
    }

    private var showsActions: Bool {
        onEdit != nil || onDelete != nil
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            header

            MarkdownView(memo.content)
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

    @ViewBuilder
    private var header: some View {
        HStack(alignment: .center, spacing: 12) {
            if let formattedTimestamp {
                Text(verbatim: formattedTimestamp)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            if isDeleting {
                ProgressView()
                    .controlSize(.small)
            }

            Spacer(minLength: 0)

            if showsActions {
                ReadingCardActionsMenu(
                    isDeleting: isDeleting,
                    onEdit: onEdit,
                    onDelete: onDelete
                )
            }
        }
    }
}

private struct ReadingCardActionsMenu: View {
    let isDeleting: Bool
    let onEdit: (() -> Void)?
    let onDelete: (() -> Void)?

    var body: some View {
        Menu {
            if let onEdit {
                Button("编辑", systemImage: "pencil", action: onEdit)
            }

            if let onDelete {
                Button("删除", systemImage: "trash", role: .destructive, action: onDelete)
            }
        } label: {
            Label("更多操作", systemImage: "ellipsis.circle")
                .labelStyle(.iconOnly)
        }
        .disabled(isDeleting)
        .help(isDeleting ? "删除中…" : "更多操作")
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
        memo: ReadingMemo(
            id: 1,
            content: ReadingCardPreviewSamples.markdownSyntaxShowcase,
            tags: ["写作"],
            updatedAt: Calendar.current.date(
                from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
            ) ?? .now
        )
    )
    .padding()
    .frame(maxWidth: 760)
    .preferredColorScheme(.light)
}

#Preview("Dark") {
    ReadingCardView(
        memo: ReadingMemo(
            id: 1,
            content: ReadingCardPreviewSamples.markdownSyntaxShowcase,
            tags: ["写作"],
            updatedAt: Calendar.current.date(
                from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
            ) ?? .now
        )
    )
    .padding()
    .frame(maxWidth: 760)
    .preferredColorScheme(.dark)
}
