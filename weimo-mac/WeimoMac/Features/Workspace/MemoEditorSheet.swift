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
        ZStack {
            WeimoSceneBackground(style: .editor)

            VStack(spacing: 18) {
                toolbar
                content
                footer
            }
            .padding(20)
        }
        .navigationTitle(draft.title)
        .frame(minWidth: 980, minHeight: 620)
        .onAppear {
            editorFocused = true
        }
    }

    private var toolbar: some View {
        VStack(spacing: 14) {
            HStack(alignment: .top, spacing: 14) {
                WeimoGlassPanel(role: .toolbar, spacing: 10, padding: 16) {
                    Text("布局")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)

                    Picker("布局", selection: $presentationMode) {
                        ForEach(PresentationMode.allCases) { mode in
                            Text(mode.title).tag(mode)
                        }
                    }
                    .pickerStyle(.segmented)
                    .frame(width: 240)
                }

                Spacer(minLength: 0)

                Button {
                    findNavigatorPresented = true
                    editorFocused = true
                } label: {
                    Label("查找", systemImage: "magnifyingglass")
                }
                .weimoGlassButton()
                .accessibilityIdentifier("editor.find")
            }

            WeimoGlassPanel(role: .toolbar, spacing: 12, padding: 14) {
                ScrollView(.horizontal, showsIndicators: false) {
                    WeimoGlassGroup(spacing: 10) {
                        HStack(spacing: 10) {
                            ForEach(EditorTool.allCases) { tool in
                                Button {
                                    apply(tool.action)
                                } label: {
                                    Label(tool.title, systemImage: tool.systemImage)
                                }
                                .weimoGlassButton()
                                .keyboardShortcut(tool.key, modifiers: tool.modifiers)
                            }
                        }
                        .padding(.vertical, 1)
                    }
                }
            }
        }
    }

    @ViewBuilder
    private var content: some View {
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

    private var editorPane: some View {
        VStack(alignment: .leading, spacing: 14) {
            paneHeader(title: "Markdown", subtitle: "高对比度编辑区保持输入可读性")

            TextEditor(text: $markdown, selection: $selection)
                .font(.system(.body, design: .monospaced))
                .focused($editorFocused)
                .findNavigator(isPresented: $findNavigatorPresented)
                .scrollContentBackground(.hidden)
                .padding(14)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                .background(editorContentBackground)
                .accessibilityIdentifier("editor.text")
        }
        .padding(18)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .weimoGlassSurface(.editorPane)
    }

    private var previewPane: some View {
        VStack(alignment: .leading, spacing: 14) {
            paneHeader(title: "预览", subtitle: "结构、标签和代码块实时反映当前内容")

            ScrollView {
                MarkdownPreviewView(markdown: markdown)
                    .padding(18)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .background(editorContentBackground)
        }
        .padding(18)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .weimoGlassSurface(.editorPane)
    }

    private var footer: some View {
        HStack(spacing: 18) {
            footerStats

            Spacer(minLength: 0)

            Button("取消", role: .cancel, action: onCancel)
                .weimoGlassButton()
                .keyboardShortcut(.escape, modifiers: [])
                .accessibilityIdentifier("editor.cancel")

            Button(draft.saveLabel) {
                Task { await onSave(markdown) }
            }
            .weimoGlassButton(prominent: true)
            .keyboardShortcut("s")
            .disabled(isSaving || markdown.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            .accessibilityIdentifier("editor.save")
        }
        .padding(.horizontal, 18)
        .padding(.vertical, 16)
        .weimoGlassSurface(.toolbar)
    }

    private func paneHeader(title: String, subtitle: String) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.headline)

            Text(subtitle)
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
    }

    private var editorContentBackground: some View {
        RoundedRectangle(cornerRadius: 18, style: .continuous)
            .fill(Color(nsColor: .textBackgroundColor).opacity(0.78))
            .overlay {
                RoundedRectangle(cornerRadius: 18, style: .continuous)
                    .strokeBorder(Color.white.opacity(0.08), lineWidth: 1)
            }
    }

    @ViewBuilder
    private var footerStats: some View {
        let stats = MemoContent.editorStats(for: markdown)

        HStack(spacing: 14) {
            Text("\(stats.wordCount) 词")
            Text("\(stats.characterCount) 字符")
            Text("最后一行用 #标签/路径 收束")

            if stats.tagCount > 0 {
                WeimoGlassGroup(spacing: 8) {
                    HStack(spacing: 8) {
                        Text("标签")
                            .foregroundStyle(.secondary)

                        ForEach(stats.tags, id: \.self) { tag in
                            Text("#\(tag)")
                                .font(.caption)
                                .padding(.horizontal, 10)
                                .padding(.vertical, 6)
                                .weimoGlassSurface(.chip, tint: Color.accentColor.opacity(0.1))
                        }
                    }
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
