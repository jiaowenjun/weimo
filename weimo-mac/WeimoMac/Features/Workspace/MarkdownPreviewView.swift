import SwiftUI

enum MarkdownCardTextStyle {
    case title3
    case headline
    case body
}

enum MarkdownFontWeight {
    case regular
    case semibold
    case bold
}

struct MarkdownHeadingTypographyToken {
    let textStyle: MarkdownCardTextStyle
    let weight: MarkdownFontWeight
}

enum MarkdownCardStyleTokens {
    static let blockSpacing: CGFloat = 12
    static let itemSpacing: CGFloat = 8
    static let paragraphLineSpacing: CGFloat = 3
    static let maximumTextLines = 4
    static let maximumListLines = 2
    static let maximumCodeLines = 8
    static let maximumListItems = 4
    static let maximumTableRows = 3
    static let bulletSize: CGFloat = 5
    static let quoteSpacing: CGFloat = 10
    static let quoteBarWidth: CGFloat = 3
    static let codePadding: CGFloat = 12
    static let codeCornerRadius: CGFloat = 12
    static let orderedListNumberWidth: CGFloat = 24
    static let tagSpacing: CGFloat = 6
    static let tagHorizontalPadding: CGFloat = 8
    static let tagVerticalPadding: CGFloat = 4
    static let tagCornerRadius: CGFloat = 8

    // AppKit editor consumes the same values to avoid style drift.
    static let editorLineSpacing: CGFloat = paragraphLineSpacing
    static let editorParagraphSpacing: CGFloat = 6
    static let editorHeadingParagraphSpacing: CGFloat = blockSpacing
    static let editorListParagraphSpacing: CGFloat = itemSpacing
    static let editorQuoteParagraphSpacing: CGFloat = itemSpacing
    static let editorQuoteIndent: CGFloat = quoteSpacing
    static let editorCodeParagraphSpacing: CGFloat = itemSpacing
    static let editorCodeIndent: CGFloat = codePadding

    static func headingTypography(for level: Int) -> MarkdownHeadingTypographyToken {
        switch level {
        case 1:
            return MarkdownHeadingTypographyToken(textStyle: .title3, weight: .bold)
        case 2:
            return MarkdownHeadingTypographyToken(textStyle: .headline, weight: .bold)
        default:
            return MarkdownHeadingTypographyToken(textStyle: .body, weight: .semibold)
        }
    }
}

struct MarkdownPreviewView: View {
    enum Style {
        case editor
        case card
        case cardFull

        var blockSpacing: CGFloat {
            switch self {
            case .editor:
                return 18
            case .card, .cardFull:
                return MarkdownCardStyleTokens.blockSpacing
            }
        }

        var itemSpacing: CGFloat {
            switch self {
            case .editor:
                return 10
            case .card, .cardFull:
                return MarkdownCardStyleTokens.itemSpacing
            }
        }

        var paragraphLineSpacing: CGFloat {
            switch self {
            case .editor:
                return 4
            case .card, .cardFull:
                return MarkdownCardStyleTokens.paragraphLineSpacing
            }
        }

        var textLineLimit: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return MarkdownCardStyleTokens.maximumTextLines
            case .cardFull:
                return nil
            }
        }

        var listLineLimit: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return MarkdownCardStyleTokens.maximumListLines
            case .cardFull:
                return nil
            }
        }

        var codeLineLimit: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return MarkdownCardStyleTokens.maximumCodeLines
            case .cardFull:
                return nil
            }
        }

        var maximumListItems: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return MarkdownCardStyleTokens.maximumListItems
            case .cardFull:
                return nil
            }
        }

        var maximumTableRows: Int? {
            switch self {
            case .editor:
                return nil
            case .card:
                return MarkdownCardStyleTokens.maximumTableRows
            case .cardFull:
                return nil
            }
        }

        var bulletSize: CGFloat {
            switch self {
            case .editor:
                return 6
            case .card, .cardFull:
                return MarkdownCardStyleTokens.bulletSize
            }
        }

        var quoteSpacing: CGFloat {
            switch self {
            case .editor:
                return 14
            case .card, .cardFull:
                return MarkdownCardStyleTokens.quoteSpacing
            }
        }

        var quoteBarWidth: CGFloat {
            switch self {
            case .editor:
                return 4
            case .card, .cardFull:
                return MarkdownCardStyleTokens.quoteBarWidth
            }
        }

        var codePadding: CGFloat {
            switch self {
            case .editor:
                return 16
            case .card, .cardFull:
                return MarkdownCardStyleTokens.codePadding
            }
        }

        var codeCornerRadius: CGFloat {
            switch self {
            case .editor:
                return 16
            case .card, .cardFull:
                return MarkdownCardStyleTokens.codeCornerRadius
            }
        }

        var orderedListNumberWidth: CGFloat {
            switch self {
            case .editor:
                return 28
            case .card, .cardFull:
                return MarkdownCardStyleTokens.orderedListNumberWidth
            }
        }

        var tagSpacing: CGFloat {
            switch self {
            case .editor:
                return 8
            case .card, .cardFull:
                return MarkdownCardStyleTokens.tagSpacing
            }
        }

        var tagHorizontalPadding: CGFloat {
            switch self {
            case .editor:
                return 10
            case .card, .cardFull:
                return MarkdownCardStyleTokens.tagHorizontalPadding
            }
        }

        var tagVerticalPadding: CGFloat {
            switch self {
            case .editor:
                return 5
            case .card, .cardFull:
                return MarkdownCardStyleTokens.tagVerticalPadding
            }
        }

        var tagCornerRadius: CGFloat {
            switch self {
            case .editor:
                return 10
            case .card, .cardFull:
                return MarkdownCardStyleTokens.tagCornerRadius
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
            case .card, .cardFull:
                let typography = MarkdownCardStyleTokens.headingTypography(for: level)
                return typography.swiftUIFont
            }
        }
    }

    let markdown: String
    var style: Style = .editor
    var maximumBlockCount: Int?
    var precomputedBlocks: [MarkdownBlock]?
    var showsPlaceholder = true
    var allowsTextSelection = true

    private var renderedBlocks: [MarkdownBlock] {
        if let precomputedBlocks {
            guard let maximumBlockCount else { return precomputedBlocks }
            return Array(precomputedBlocks.prefix(maximumBlockCount))
        }

        return MemoPreviewCache.shared.blocks(for: markdown, maximumBlockCount: maximumBlockCount)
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

private extension MarkdownHeadingTypographyToken {
    var swiftUIFont: Font {
        var base: Font
        switch textStyle {
        case .title3:
            base = .title3
        case .headline:
            base = .headline
        case .body:
            base = .body
        }
        return base.weight(weight.swiftUIFontWeight)
    }
}

private extension MarkdownFontWeight {
    var swiftUIFontWeight: Font.Weight {
        switch self {
        case .regular:
            return .regular
        case .semibold:
            return .semibold
        case .bold:
            return .bold
        }
    }
}

private struct MarkdownBlockView: View {
    let block: MarkdownBlock
    let style: MarkdownPreviewView.Style

    var body: some View {
        switch block {
        case let .heading(level, text):
            Text(MemoPreviewCache.shared.inlineAttributedString(for: text))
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
            Text(MemoPreviewCache.shared.previewAttributedString(for: text))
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

                        Text(MemoPreviewCache.shared.inlineAttributedString(for: item))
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

                        Text(MemoPreviewCache.shared.inlineAttributedString(for: item.text))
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

                        Text(MemoPreviewCache.shared.inlineAttributedString(for: item.text))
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

                Text(MemoPreviewCache.shared.previewAttributedString(for: text))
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
                                Text(MemoPreviewCache.shared.inlineAttributedString(for: header))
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
                                    Text(MemoPreviewCache.shared.inlineAttributedString(for: row[safe: index] ?? ""))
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
