import SwiftUI

struct SidebarTagTreeView: View {
    let store: TagSidebarStore
    var onRename: @MainActor (String, String) async -> Void = { _, _ in }

    @State private var renameTarget: TagTreeNode?
    @State private var renameDraft = ""

    var body: some View {
        Section("标签") {
            if store.isLoading {
                ProgressView("加载标签中…")
                    .foregroundStyle(.secondary)
            } else if let tagTreeError = store.tagTreeError {
                Text(tagTreeError.userMessage)
                    .foregroundStyle(.red)
                    .fixedSize(horizontal: false, vertical: true)

                Button("重试", action: reloadTagTree)
            } else if store.tagTreeRoots.isEmpty {
                Text("暂无标签")
                    .foregroundStyle(.secondary)
            } else {
                OutlineGroup(store.tagTreeRoots, children: \.children) { node in
                    Button(action: { handleTagSelection(node.path) }) {
                        SidebarFilterRow(title: node.displayTitle, isSelected: node.path == store.selectedTag)
                    }
                    .buttonStyle(.plain)
                    .accessibilityValue(node.path == store.selectedTag ? "已选中" : "")
                    .contextMenu {
                        Button("重命名") {
                            beginRename(node)
                        }
                    }
                }
            }
        }
        .sheet(item: $renameTarget) { node in
            TagRenameSheet(
                title: node.path,
                draft: $renameDraft,
                error: store.renameError?.userMessage,
                isSaving: store.isRenamingTag,
                onCancel: dismissRenameSheet,
                onSave: {
                    Task {
                        await onRename(node.path, renameDraft)
                        if store.renameError == nil {
                            dismissRenameSheet()
                        }
                    }
                }
            )
        }
    }

    private func reloadTagTree() {
        Task {
            await store.retryLoadTagTree()
        }
    }

    private func handleTagSelection(_ path: String) {
        store.selectTag(path)
    }

    private func beginRename(_ node: TagTreeNode) {
        renameDraft = node.path
        store.clearRenameError()
        renameTarget = node
    }

    private func dismissRenameSheet() {
        if store.isRenamingTag {
            return
        }

        store.clearRenameError()
        renameTarget = nil
        renameDraft = ""
    }
}

#Preview {
    let composition = AppComposition.mock()
    List {
        SidebarTagTreeView(store: TagSidebarStore(tagService: composition.tagService))
    }
}

private struct TagRenameSheet: View {
    let title: String
    @Binding var draft: String
    let error: String?
    let isSaving: Bool
    let onCancel: () -> Void
    let onSave: () -> Void

    private var trimmedDraft: String {
        draft.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var isSaveDisabled: Bool {
        trimmedDraft.isEmpty || trimmedDraft == title || isSaving
    }

    var body: some View {
        NavigationStack {
            Form {
                Section("原标签") {
                    Text(title)
                        .textSelection(.enabled)
                }

                Section("新标签") {
                    TextField("输入新的标签路径", text: $draft)
                        .textFieldStyle(.roundedBorder)
                        .disabled(isSaving)
                }

                if let error, !error.isEmpty {
                    Section {
                        Text(error)
                            .foregroundStyle(.red)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
            }
            .navigationTitle("重命名标签")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("取消", action: onCancel)
                        .disabled(isSaving)
                }

                ToolbarItem(placement: .confirmationAction) {
                    Button("保存", action: onSave)
                        .disabled(isSaveDisabled)
                }
            }
        }
        .frame(minWidth: 380, minHeight: 220)
    }
}
