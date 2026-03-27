import SwiftUI

struct TagTreeVisibleRow: Identifiable, Hashable {
    let tag: String
    let label: String
    let itemCount: Int
    let depth: Int
    let hasChildren: Bool

    var id: String { tag }
}

struct TagTreeIndex {
    let topLevelTags: [String]
    let defaultExpandedTags: Set<String>

    private let nodesByTag: [String: TagTree]
    private let parentTagByTag: [String: String]

    init(root: TagTree) {
        self.topLevelTags = root.children.map(\.tag)
        self.defaultExpandedTags = Set(topLevelTags)

        var nodesByTag: [String: TagTree] = [:]
        var parentTagByTag: [String: String] = [:]

        func index(nodes: [TagTree], parentTag: String?) {
            for node in nodes {
                nodesByTag[node.tag] = node

                if let parentTag {
                    parentTagByTag[node.tag] = parentTag
                }

                index(nodes: node.children, parentTag: node.tag)
            }
        }

        index(nodes: root.children, parentTag: nil)

        self.nodesByTag = nodesByTag
        self.parentTagByTag = parentTagByTag
    }

    func contains(_ tag: String) -> Bool {
        nodesByTag[tag] != nil
    }

    func ancestorTags(for tag: String) -> [String] {
        guard contains(tag) else { return [] }

        var ancestors: [String] = []
        var currentTag = parentTagByTag[tag]

        while let tag = currentTag {
            ancestors.append(tag)
            currentTag = parentTagByTag[tag]
        }

        return ancestors.reversed()
    }

    func expandedTags(revealing tag: String, from expandedTags: Set<String>) -> Set<String> {
        guard contains(tag) else { return expandedTags }
        return expandedTags.union(ancestorTags(for: tag))
    }

    func visibleRows(expandedTags: Set<String>) -> [TagTreeVisibleRow] {
        var rows: [TagTreeVisibleRow] = []

        func appendRows(for tags: [String], depth: Int) {
            for tag in tags {
                guard let node = nodesByTag[tag] else { continue }

                rows.append(
                    TagTreeVisibleRow(
                        tag: node.tag,
                        label: node.label,
                        itemCount: node.itemCount,
                        depth: depth,
                        hasChildren: !node.children.isEmpty
                    )
                )

                guard expandedTags.contains(tag) else { continue }
                appendRows(for: node.children.map(\.tag), depth: depth + 1)
            }
        }

        appendRows(for: topLevelTags, depth: 0)
        return rows
    }
}

struct TagTreeOutlineView: View {
    let index: TagTreeIndex
    let selectedTag: String
    @Binding var expandedTags: Set<String>
    let onSelect: (String) -> Void

    private let rowHeight: CGFloat = 28
    private let minimumHeight: CGFloat = 140
    private let maximumHeight: CGFloat = 320

    private var visibleRows: [TagTreeVisibleRow] {
        index.visibleRows(expandedTags: expandedTags)
    }

    private var selection: Binding<String?> {
        Binding(
            get: { selectedTag.isEmpty ? nil : selectedTag },
            set: { newValue in
                guard let newValue, newValue != selectedTag else { return }
                onSelect(newValue)
            }
        )
    }

    private var idealHeight: CGFloat {
        let contentHeight = CGFloat(visibleRows.count) * rowHeight + 12
        return min(max(contentHeight, minimumHeight), maximumHeight)
    }

    var body: some View {
        ScrollViewReader { proxy in
            List(selection: selection) {
                ForEach(visibleRows) { row in
                    TagTreeOutlineRow(
                        row: row,
                        isExpanded: expandedTags.contains(row.tag),
                        isSelected: selectedTag == row.tag,
                        onToggleExpanded: { toggleExpanded(for: row.tag) }
                    )
                    .id(row.tag)
                    .tag(row.tag as String?)
                    .listRowInsets(EdgeInsets(top: 0, leading: 8, bottom: 0, trailing: 8))
                    .listRowSeparator(.hidden)
                    .listRowBackground(Color.clear)
                }
            }
            .listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(Color.clear)
            .environment(\.defaultMinListRowHeight, rowHeight)
            .frame(minHeight: minimumHeight, idealHeight: idealHeight, maxHeight: maximumHeight)
            .onAppear {
                scrollToSelection(using: proxy)
            }
            .onChange(of: selectedTag) { _, _ in
                scrollToSelection(using: proxy)
            }
            .onChange(of: visibleRows.map(\.id)) { _, _ in
                scrollToSelection(using: proxy)
            }
        }
    }

    private func toggleExpanded(for tag: String) {
        if expandedTags.contains(tag) {
            expandedTags.remove(tag)
        } else {
            expandedTags.insert(tag)
        }
    }

    private func scrollToSelection(using proxy: ScrollViewProxy) {
        guard !selectedTag.isEmpty else { return }
        guard visibleRows.contains(where: { $0.tag == selectedTag }) else { return }

        DispatchQueue.main.async {
            withAnimation(.snappy(duration: 0.18, extraBounce: 0)) {
                proxy.scrollTo(selectedTag, anchor: .center)
            }
        }
    }
}

private struct TagTreeOutlineRow: View {
    let row: TagTreeVisibleRow
    let isExpanded: Bool
    let isSelected: Bool
    let onToggleExpanded: () -> Void

    private var indentationWidth: CGFloat {
        CGFloat(row.depth) * 14
    }

    var body: some View {
        HStack(spacing: 8) {
            Color.clear
                .frame(width: indentationWidth, height: 1)

            if row.hasChildren {
                Button(action: onToggleExpanded) {
                    Image(systemName: "chevron.right")
                        .font(.system(size: 10, weight: .semibold))
                        .foregroundStyle(WeimoTheme.secondaryText)
                        .rotationEffect(.degrees(isExpanded ? 90 : 0))
                        .frame(width: 12, height: 12)
                }
                .buttonStyle(.plain)
                .accessibilityIdentifier("workspace.tagTree.disclosure.\(row.tag)")
            } else {
                Color.clear
                    .frame(width: 12, height: 12)
            }

            Text(row.label)
                .font(.system(size: 13, weight: .medium))
                .lineLimit(1)

            Spacer(minLength: 8)

            Text("\(row.itemCount)")
                .font(.system(size: 11, weight: .semibold, design: .rounded))
                .monospacedDigit()
                .foregroundStyle(WeimoTheme.secondaryText)
                .padding(.horizontal, 7)
                .padding(.vertical, 3)
                .background(
                    Capsule(style: .continuous)
                        .fill(isSelected ? WeimoTheme.primary.opacity(0.16) : WeimoTheme.accentFill)
                )
        }
        .frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("workspace.tagTree.row.\(row.tag)")
        .accessibilityValue(isSelected ? "selected" : "unselected")
    }
}
