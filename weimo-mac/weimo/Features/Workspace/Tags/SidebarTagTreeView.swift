import SwiftUI

struct SidebarTagTreeView: View {
    let store: TagSidebarStore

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
                }
            }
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
}

#Preview {
    let composition = AppComposition.mock()
    List {
        SidebarTagTreeView(store: TagSidebarStore(tagService: composition.tagService))
    }
}
