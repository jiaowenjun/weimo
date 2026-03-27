import SwiftUI

struct MemoEditorSheet: View {
    let draft: MemoEditorDraft
    let isSaving: Bool
    let onSave: (String) async -> Void
    let onCancel: () -> Void

    @StateObject private var editorState: RichMarkdownEditorState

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
        _editorState = StateObject(
            wrappedValue: RichMarkdownEditorState(markdown: draft.initialMarkdown)
        )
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
            DispatchQueue.main.async {
                editorState.focusEditor()
            }
        }
    }

    private var toolbar: some View {
        VStack(spacing: 14) {
            HStack(alignment: .top, spacing: 14) {
                WeimoGlassPanel(role: .toolbar, spacing: 10, padding: 16) {
                    Text("富文本 Markdown")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)

                    Text("基础 Markdown 会自动转换成所见即所得样式，保存时仍回写成 Markdown。")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                        .frame(maxWidth: 320, alignment: .leading)
                }

                Spacer(minLength: 0)

                Button {
                    editorState.showFindNavigator()
                    editorState.focusEditor()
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
                                    editorState.apply(tool.action)
                                    editorState.focusEditor()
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

    private var content: some View {
        editorPane
    }

    private var editorPane: some View {
        VStack(alignment: .leading, spacing: 14) {
            paneHeader(title: "笔记", subtitle: "行首输入 #、-、1.、> 或 **text** 会自动转换")

            RichMarkdownEditor(
                state: editorState,
                accessibilityIdentifier: "editor.text"
            )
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
                Task { await onSave(editorState.markdown) }
            }
            .weimoGlassButton(prominent: true)
            .keyboardShortcut("s")
            .disabled(isSaving || !editorState.canSave)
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
        let stats = editorState.stats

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
