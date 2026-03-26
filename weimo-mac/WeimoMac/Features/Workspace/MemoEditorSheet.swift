import SwiftUI

struct MemoEditorSheet: View {
    let draft: MemoEditorDraft
    let isSaving: Bool
    let onSave: (String) async -> Void
    let onCancel: () -> Void

    @State private var markdown: String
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
            HSplitView {
                VStack(alignment: .leading, spacing: 12) {
                    Text("Markdown")
                        .font(.headline)

                    TextEditor(text: $markdown)
                        .font(.system(.body, design: .monospaced))
                        .focused($editorFocused)
                        .padding(10)
                        .background(
                            RoundedRectangle(cornerRadius: 16, style: .continuous)
                                .fill(Color.primary.opacity(0.04))
                        )
                        .accessibilityIdentifier("editor.text")
                }
                .padding(20)

                VStack(alignment: .leading, spacing: 12) {
                    Text("预览")
                        .font(.headline)

                    ScrollView {
                        VStack(alignment: .leading, spacing: 12) {
                            if markdown.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                                Text("在左侧输入 Markdown，右侧会实时预览。")
                                    .foregroundStyle(.secondary)
                            } else {
                                Text(MemoContent.previewAttributedString(for: markdown))
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                    .textSelection(.enabled)
                            }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(16)
                    }
                    .background(
                        RoundedRectangle(cornerRadius: 16, style: .continuous)
                            .fill(Color.primary.opacity(0.04))
                    )
                }
                .padding(20)
            }

            Divider()

            HStack {
                Text("最后一行使用 `#标签/路径` 解析 tags。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)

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
}
