import SwiftUI

struct MarkdownPreviewView: View {
    enum Style {
        case editor
        case card

        var blockSpacing: CGFloat {
            switch self {
            case .editor:
                return 18
            case .card:
                return 12
            }
        }

        var itemSpacing: CGFloat {
            switch self {
            case .editor:
                return 10
            case .card:
                return 8
            }
        }

        var paragraphLineSpacing: CGFloat {
            switch self {
            case .editor:
                return 4
            case .card:
                return 3
            }
        }

        var textLineLimit: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return 4
            }
        }

        var listLineLimit: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return 2
            }
        }

        var codeLineLimit: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return 8
            }
        }

        var maximumListItems: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return 4
            }
        }

        var maximumTableRows: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return 3
            }
        }

        var bulletSize: CGFloat {
            switch self {
            case .editor:
                return 6
            case .card:
                return 5
            }
        }

        var quoteSpacing: CGFloat {
            switch self {
            case .editor:
                return 14
            case .card:
                return 10
            }
        }

        var quoteBarWidth: CGFloat {
            switch self {
            case .editor:
                return 4
            case .card:
                return 3
            }
        }

        var codePadding: CGFloat {
            switch self {
            case .editor:
                return 16
            case .card:
                return 12
            }
        }

        var codeCornerRadius: CGFloat {
            switch self {
            case .editor:
                return 16
            case .card:
                return 12
            }
        }

        var orderedListNumberWidth: CGFloat {
            switch self {
            case .editor:
                return 28
            case .card:
                return 24
            }
        }

        var tagSpacing: CGFloat {
            switch self {
            case .editor:
                return 8
            case .card:
                return 6
            }
        }

        var tagHorizontalPadding: CGFloat {
            switch self {
            case .editor:
                return 10
            case .card:
                return 8
            }
        }

        var tagVerticalPadding: CGFloat {
            switch self {
            case .editor:
                return 5
            case .card:
                return 4
            }
        }

        var tagCornerRadius: CGFloat {
            switch self {
            case .editor:
                return 10
            case .card:
                return 8
            }
        }

        func headingFont(for level: Int) -> Font {
            switch self {
            case .editor:
                switch level {
                case 1:
                    return .system(size: 30, weight: .bold, design: .rounded)
                case 2:
                    return .system(size: 24, weight: .bold, design: .rounded)
                case 3:
                    return .system(size: 20, weight: .semibold, design: .rounded)
                case 4:
                    return .title3
                default:
                    return .headline
                }
            case .card:
                switch level {
                case 1:
                    return .title3
                case 2:
                    return .headline
                default:
                    return .body.weight(.semibold)
                }
            }
        }
    }

    let markdown: String
    var style: Style = .editor
    var maximumBlockCount: Int?
    var showsPlaceholder = true
    var allowsTextSelection = true

    private var blocks: [MarkdownBlock] {
        MemoContent.blocks(for: markdown)
    }

    private var renderedBlocks: [MarkdownBlock] {
        guard let maximumBlockCount else { return blocks }
        return Array(blocks.prefix(maximumBlockCount))
    }

    var body: some View {
        Group {
            if allowsTextSelection {
                content
                    .textSelection(.enabled)
            } else {
                content
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder
    private var content: some View {
        VStack(alignment: .leading, spacing: style.blockSpacing) {
                if renderedBlocks.isEmpty {
                    if showsPlaceholder {
                        Text("在左侧输入 Markdown，右侧会实时预览。")
                            .foregroundStyle(WeimoTheme.secondaryText)
                    }
                } else {
                ForEach(Array(renderedBlocks.enumerated()), id: \.offset) { _, block in
                    MarkdownBlockView(block: block, style: style)
                }
            }
        }
    }
}

private struct MarkdownBlockView: View {
    let block: MarkdownBlock
    let style: MarkdownPreviewView.Style

    var body: some View {
        switch block {
        case let .heading(level, text):
            Text(MemoContent.inlineAttributedString(for: text))
                .font(style.headingFont(for: level))
                .fontWeight(.bold)
                .lineLimit(style.textLineLimit)
                .frame(maxWidth: .infinity, alignment: .leading)

        case let .tagLine(tags):
            HStack(spacing: style.tagSpacing) {
                ForEach(Array(tags.enumerated()), id: \.offset) { _, tag in
                    MarkdownTagChip(tag: tag, style: style)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)

        case let .paragraph(text):
            Text(MemoContent.previewAttributedString(for: text))
                .frame(maxWidth: .infinity, alignment: .leading)
                .lineSpacing(style.paragraphLineSpacing)
                .lineLimit(style.textLineLimit)

        case let .unorderedList(items):
            VStack(alignment: .leading, spacing: style.itemSpacing) {
                ForEach(Array(displayedListItems(items).enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .top, spacing: 10) {
                        Circle()
                            .fill(WeimoTheme.secondaryText)
                            .frame(width: style.bulletSize, height: style.bulletSize)
                            .padding(.top, 8)

                        Text(MemoContent.inlineAttributedString(for: item))
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .lineLimit(style.listLineLimit)
                    }
                }
            }

        case let .orderedList(items):
            VStack(alignment: .leading, spacing: style.itemSpacing) {
                ForEach(Array(displayedListItems(items).enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .top, spacing: 10) {
                        Text("\(item.number).")
                            .font(.body.weight(.semibold))
                            .foregroundStyle(WeimoTheme.secondaryText)
                            .frame(width: style.orderedListNumberWidth, alignment: .trailing)

                        Text(MemoContent.inlineAttributedString(for: item.text))
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .lineLimit(style.listLineLimit)
                    }
                }
            }

        case let .taskList(items):
            VStack(alignment: .leading, spacing: style.itemSpacing) {
                ForEach(Array(displayedListItems(items).enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .top, spacing: 10) {
                        Image(systemName: item.isCompleted ? "checkmark.square.fill" : "square")
                            .foregroundStyle(item.isCompleted ? WeimoTheme.primary : WeimoTheme.secondaryText)
                            .padding(.top, 2)

                        Text(MemoContent.inlineAttributedString(for: item.text))
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .lineLimit(style.listLineLimit)
                    }
                }
            }

        case let .blockquote(text):
            HStack(alignment: .top, spacing: style.quoteSpacing) {
                RoundedRectangle(cornerRadius: 999, style: .continuous)
                    .fill(WeimoTheme.primary.opacity(0.45))
                    .frame(width: style.quoteBarWidth)

                Text(MemoContent.previewAttributedString(for: text))
                    .foregroundStyle(WeimoTheme.secondaryText)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .lineSpacing(style.paragraphLineSpacing)
                    .lineLimit(style.textLineLimit)
            }
            .padding(.vertical, 2)

        case let .codeBlock(language, code):
            VStack(alignment: .leading, spacing: style.itemSpacing) {
                if let language, !language.isEmpty {
                    Text(language.uppercased())
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(WeimoTheme.secondaryText)
                }

                ScrollView(.horizontal, showsIndicators: false) {
                    Text(code.isEmpty ? " " : code)
                        .font(.system(.body, design: .monospaced))
                        .lineLimit(style.codeLineLimit)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(style.codePadding)
                }
                .background(
                    RoundedRectangle(cornerRadius: style.codeCornerRadius, style: .continuous)
                        .fill(WeimoTheme.panelSoft)
                )
            }

        case let .table(headers, rows):
            let displayedRows = displayedTableRows(rows)

            ScrollView(.horizontal, showsIndicators: false) {
                VStack(alignment: .leading, spacing: 0) {
                    Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: style.itemSpacing) {
                        GridRow {
                            ForEach(Array(headers.enumerated()), id: \.offset) { _, header in
                                Text(MemoContent.inlineAttributedString(for: header))
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(WeimoTheme.secondaryText)
                                    .lineLimit(style.listLineLimit)
                            }
                        }

                        Rectangle()
                            .fill(WeimoTheme.border.opacity(0.6))
                            .frame(height: 1)
                            .gridCellColumns(max(headers.count, 1))

                        ForEach(Array(displayedRows.enumerated()), id: \.offset) { _, row in
                            GridRow {
                                ForEach(0..<max(headers.count, row.count), id: \.self) { index in
                                    Text(MemoContent.inlineAttributedString(for: row[safe: index] ?? ""))
                                        .frame(maxWidth: .infinity, alignment: .leading)
                                        .lineLimit(style.listLineLimit)
                                }
                            }
                        }
                    }
                    .padding(style.codePadding)
                }
                .background(
                    RoundedRectangle(cornerRadius: style.codeCornerRadius, style: .continuous)
                        .fill(WeimoTheme.panelSoft)
                )
            }

        case .thematicBreak:
            Divider()
                .padding(.vertical, 2)
        }
    }

    private func displayedListItems<T>(_ items: [T]) -> [T] {
        guard let maximumListItems = style.maximumListItems else { return items }
        return Array(items.prefix(maximumListItems))
    }

    private func displayedTableRows(_ rows: [[String]]) -> [[String]] {
        guard let maximumTableRows = style.maximumTableRows else { return rows }
        return Array(rows.prefix(maximumTableRows))
    }
}

private struct MarkdownTagChip: View {
    let tag: String
    let style: MarkdownPreviewView.Style

    var body: some View {
        Text("#\(tag)")
            .font(.caption)
            .foregroundStyle(WeimoTheme.primary)
            .lineLimit(1)
            .padding(.horizontal, style.tagHorizontalPadding)
            .padding(.vertical, style.tagVerticalPadding)
            .background(
                RoundedRectangle(cornerRadius: style.tagCornerRadius, style: .continuous)
                    .fill(WeimoTheme.accentFill)
            )
            .fixedSize()
    }
}

private extension Collection {
    subscript(safe index: Index) -> Element? {
        indices.contains(index) ? self[index] : nil
    }
}
