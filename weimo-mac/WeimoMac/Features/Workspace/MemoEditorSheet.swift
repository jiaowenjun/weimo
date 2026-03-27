import SwiftUI

struct MemoEditorSheet: View {
    let draft: MemoEditorDraft
    let isSaving: Bool
    let onSave: (String) async -> Void
    let onCancel: () -> Void

    @State private var markdown: String
    @State private var selection: TextSelection?
    @State private var presentationMode: PresentationMode = .split
    @State private var findNavigatorPresented = false
    @FocusState private var editorFocused: Bool

    init(
        draft: MemoEditorDraft,
        isSaving: Bool,
        onSave: @escaping (String) async -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.draft = draft
        self.isSaving = isSaving
        self.onSave = onSave
        self.onCancel = onCancel
        _markdown = State(initialValue: draft.initialMarkdown)
    }

    var body: some View {
        VStack(spacing: 0) {
            toolbar

            Group {
                switch presentationMode {
                case .write:
                    editorPane
                case .preview:
                    previewPane
                case .split:
                    HSplitView {
                        editorPane
                        previewPane
                    }
                }
            }

            Divider()

            HStack {
                footerStats

                Spacer()

                Button("取消", role: .cancel, action: onCancel)
                    .keyboardShortcut(.escape, modifiers: [])

                Button(draft.saveLabel) {
                    Task { await onSave(markdown) }
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut("s")
                .disabled(isSaving || markdown.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                .accessibilityIdentifier("editor.save")
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 14)
        }
        .navigationTitle(draft.title)
        .frame(minWidth: 980, minHeight: 620)
        .onAppear {
            editorFocused = true
        }
    }

    private var toolbar: some View {
        VStack(spacing: 12) {
            HStack(spacing: 12) {
                Picker("布局", selection: $presentationMode) {
                    ForEach(PresentationMode.allCases) { mode in
                        Text(mode.title).tag(mode)
                    }
                }
                .pickerStyle(.segmented)
                .frame(width: 240)

                Spacer()

                Button {
                    findNavigatorPresented = true
                    editorFocused = true
                } label: {
                    Label("查找", systemImage: "magnifyingglass")
                }
                .buttonStyle(.bordered)
            }

            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 10) {
                    ForEach(EditorTool.allCases) { tool in
                        Button {
                            apply(tool.action)
                        } label: {
                            Label(tool.title, systemImage: tool.systemImage)
                        }
                        .buttonStyle(.bordered)
                        .keyboardShortcut(tool.key, modifiers: tool.modifiers)
                    }
                }
                .padding(.vertical, 1)
            }
        }
        .padding(.horizontal, 20)
        .padding(.top, 18)
        .padding(.bottom, 12)
    }

    private var editorPane: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Markdown")
                .font(.headline)

            TextEditor(text: $markdown, selection: $selection)
                .font(.system(.body, design: .monospaced))
                .focused($editorFocused)
                .findNavigator(isPresented: $findNavigatorPresented)
                .scrollContentBackground(.hidden)
                .padding(10)
                .background(
                    RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .fill(Color.primary.opacity(0.04))
                )
                .accessibilityIdentifier("editor.text")
        }
        .padding(20)
    }

    private var previewPane: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("预览")
                .font(.headline)

            ScrollView {
                MarkdownPreviewView(markdown: markdown)
                    .padding(16)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .background(
                RoundedRectangle(cornerRadius: 16, style: .continuous)
                    .fill(Color.primary.opacity(0.04))
            )
        }
        .padding(20)
    }

    @ViewBuilder
    private var footerStats: some View {
        let stats = MemoContent.editorStats(for: markdown)

        HStack(spacing: 14) {
            Text("\(stats.wordCount) 词")
            Text("\(stats.characterCount) 字符")
            Text("最后一行用 #标签/路径 收束")

            if stats.tagCount > 0 {
                Text("标签")
                    .foregroundStyle(.secondary)

                ForEach(stats.tags, id: \.self) { tag in
                    Text("#\(tag)")
                        .font(.caption)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 4)
                        .background(
                            Capsule()
                                .fill(Color.primary.opacity(0.08))
                        )
                }
            }
        }
        .font(.footnote)
        .foregroundStyle(.secondary)
    }

    private func apply(_ action: MarkdownEditAction) {
        let selectedRange = Self.nsRange(from: selection, in: markdown)
        let result = MemoContent.applyEditAction(action, to: markdown, selectedRange: selectedRange)
        markdown = result.text
        selection = Self.textSelection(from: result.selectedRange, in: markdown)
        editorFocused = true
    }

    private static func nsRange(from selection: TextSelection?, in text: String) -> NSRange? {
        guard let selection else { return nil }

        switch selection.indices {
        case let .selection(range):
            return NSRange(range, in: text)
        case .multiSelection:
            return nil
        @unknown default:
            return nil
        }
    }

    private static func textSelection(from range: NSRange, in text: String) -> TextSelection? {
        guard let swiftRange = Range(range, in: text) else { return nil }
        return TextSelection(range: swiftRange)
    }
}

private enum PresentationMode: String, CaseIterable, Identifiable {
    case write
    case preview
    case split

    var id: String { rawValue }

    var title: String {
        switch self {
        case .write:
            return "编辑"
        case .preview:
            return "预览"
        case .split:
            return "分栏"
        }
    }
}

private enum EditorTool: String, CaseIterable, Identifiable {
    case heading
    case bold
    case italic
    case inlineCode
    case quote
    case bulletList
    case taskList
    case codeBlock

    var id: String { rawValue }

    var title: String {
        switch self {
        case .heading:
            return "标题"
        case .bold:
            return "加粗"
        case .italic:
            return "斜体"
        case .inlineCode:
            return "行内代码"
        case .quote:
            return "引用"
        case .bulletList:
            return "列表"
        case .taskList:
            return "待办"
        case .codeBlock:
            return "代码块"
        }
    }

    var systemImage: String {
        switch self {
        case .heading:
            return "textformat.size"
        case .bold:
            return "bold"
        case .italic:
            return "italic"
        case .inlineCode:
            return "chevron.left.forwardslash.chevron.right"
        case .quote:
            return "text.quote"
        case .bulletList:
            return "list.bullet"
        case .taskList:
            return "checklist"
        case .codeBlock:
            return "curlybraces.square"
        }
    }

    var action: MarkdownEditAction {
        switch self {
        case .heading:
            return .heading
        case .bold:
            return .bold
        case .italic:
            return .italic
        case .inlineCode:
            return .inlineCode
        case .quote:
            return .quote
        case .bulletList:
            return .bulletList
        case .taskList:
            return .taskList
        case .codeBlock:
            return .codeBlock
        }
    }

    var key: KeyEquivalent {
        switch self {
        case .heading:
            return "1"
        case .bold:
            return "b"
        case .italic:
            return "i"
        case .inlineCode:
            return "e"
        case .quote:
            return "'"
        case .bulletList:
            return "8"
        case .taskList:
            return "t"
        case .codeBlock:
            return "k"
        }
    }

    var modifiers: EventModifiers {
        switch self {
        case .heading:
            return [.command]
        case .bold, .italic:
            return [.command]
        case .inlineCode, .quote, .taskList:
            return [.command, .option]
        case .bulletList:
            return [.command, .shift]
        case .codeBlock:
            return [.command, .option]
        }
    }
}
