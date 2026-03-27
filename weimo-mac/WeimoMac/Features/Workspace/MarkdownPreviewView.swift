import SwiftUI

struct MarkdownPreviewView: View {
    let markdown: String

    private var blocks: [MarkdownBlock] {
        MemoContent.blocks(for: markdown)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            if blocks.isEmpty {
                Text("在左侧输入 Markdown，右侧会实时预览。")
                    .foregroundStyle(.secondary)
            } else {
                ForEach(Array(blocks.enumerated()), id: \.offset) { _, block in
                    MarkdownBlockView(block: block)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .textSelection(.enabled)
    }
}

private struct MarkdownBlockView: View {
    let block: MarkdownBlock

    var body: some View {
        switch block {
        case let .heading(level, text):
            Text(MemoContent.inlineAttributedString(for: text))
                .font(font(for: level))
                .fontWeight(.bold)
                .frame(maxWidth: .infinity, alignment: .leading)

        case let .paragraph(text):
            Text(MemoContent.previewAttributedString(for: text))
                .frame(maxWidth: .infinity, alignment: .leading)
                .lineSpacing(4)

        case let .unorderedList(items):
            VStack(alignment: .leading, spacing: 10) {
                ForEach(Array(items.enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .top, spacing: 10) {
                        Circle()
                            .fill(Color.secondary)
                            .frame(width: 6, height: 6)
                            .padding(.top, 8)

                        Text(MemoContent.inlineAttributedString(for: item))
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            }

        case let .orderedList(items):
            VStack(alignment: .leading, spacing: 10) {
                ForEach(Array(items.enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .top, spacing: 10) {
                        Text("\(item.number).")
                            .font(.body.weight(.semibold))
                            .foregroundStyle(.secondary)
                            .frame(width: 28, alignment: .trailing)

                        Text(MemoContent.inlineAttributedString(for: item.text))
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            }

        case let .taskList(items):
            VStack(alignment: .leading, spacing: 10) {
                ForEach(Array(items.enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .top, spacing: 10) {
                        Image(systemName: item.isCompleted ? "checkmark.square.fill" : "square")
                            .foregroundStyle(item.isCompleted ? Color.accentColor : Color.secondary)
                            .padding(.top, 2)

                        Text(MemoContent.inlineAttributedString(for: item.text))
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            }

        case let .blockquote(text):
            HStack(alignment: .top, spacing: 14) {
                RoundedRectangle(cornerRadius: 999, style: .continuous)
                    .fill(Color.accentColor.opacity(0.45))
                    .frame(width: 4)

                Text(MemoContent.previewAttributedString(for: text))
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.vertical, 2)

        case let .codeBlock(language, code):
            VStack(alignment: .leading, spacing: 10) {
                if let language, !language.isEmpty {
                    Text(language.uppercased())
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                }

                ScrollView(.horizontal, showsIndicators: false) {
                    Text(code.isEmpty ? " " : code)
                        .font(.system(.body, design: .monospaced))
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(16)
                }
                .background(
                    RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .fill(Color.primary.opacity(0.05))
                )
            }

        case let .table(headers, rows):
            ScrollView(.horizontal, showsIndicators: false) {
                VStack(alignment: .leading, spacing: 0) {
                    Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 10) {
                        GridRow {
                            ForEach(Array(headers.enumerated()), id: \.offset) { _, header in
                                Text(MemoContent.inlineAttributedString(for: header))
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(.secondary)
                            }
                        }

                        Rectangle()
                            .fill(Color.secondary.opacity(0.15))
                            .frame(height: 1)
                            .gridCellColumns(max(headers.count, 1))

                        ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                            GridRow {
                                ForEach(0..<max(headers.count, row.count), id: \.self) { index in
                                    Text(MemoContent.inlineAttributedString(for: row[safe: index] ?? ""))
                                        .frame(maxWidth: .infinity, alignment: .leading)
                                }
                            }
                        }
                    }
                    .padding(16)
                }
                .background(
                    RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .fill(Color.primary.opacity(0.05))
                )
            }

        case .thematicBreak:
            Divider()
                .padding(.vertical, 2)
        }
    }

    private func font(for level: Int) -> Font {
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
    }
}

private extension Collection {
    subscript(safe index: Index) -> Element? {
        indices.contains(index) ? self[index] : nil
    }
}
