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
        self.defaultExpandedTags = []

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

    private var visibleRows: [TagTreeVisibleRow] {
        index.visibleRows(expandedTags: expandedTags)
    }

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 4) {
            ForEach(visibleRows) { row in
                TagTreeOutlineRow(
                    row: row,
                    isExpanded: expandedTags.contains(row.tag),
                    isSelected: selectedTag == row.tag,
                    onToggleExpanded: { toggleExpanded(for: row.tag) },
                    onSelect: { onSelect(row.tag) }
                )
                .id(row.tag)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func toggleExpanded(for tag: String) {
        if expandedTags.contains(tag) {
            expandedTags.remove(tag)
        } else {
            expandedTags.insert(tag)
        }
    }
}

private struct TagTreeOutlineRow: View {
    let row: TagTreeVisibleRow
    let isExpanded: Bool
    let isSelected: Bool
    let onToggleExpanded: () -> Void
    let onSelect: () -> Void

    private var indentationWidth: CGFloat {
        CGFloat(row.depth) * 14
    }

    private var selectionBackground: some View {
        RoundedRectangle(cornerRadius: 12, style: .continuous)
            .fill(isSelected ? WeimoTheme.primary.opacity(0.1) : Color.clear)
            .overlay {
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .strokeBorder(
                        isSelected ? WeimoTheme.primary.opacity(0.18) : Color.clear,
                        lineWidth: 1
                    )
            }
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
        .padding(.horizontal, 8)
        .frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
        .background(selectionBackground)
        .contentShape(Rectangle())
        .gesture(
            TapGesture().onEnded { onSelect() },
            including: .gesture
        )
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("workspace.tagTree.row.\(row.tag)")
        .accessibilityValue(isSelected ? "selected" : "unselected")
    }
}
