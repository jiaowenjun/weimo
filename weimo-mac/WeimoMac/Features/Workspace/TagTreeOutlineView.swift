import SwiftUI

struct TagTreeVisibleRow: Identifiable, Hashable {
    let tag: String
    let label: String
    let itemCount: Int
    let depth: Int
    let hasChildren: Bool

    var id: String { tag }
}

private final class TagTreeVisibleRowsCache {
    private let lock = NSLock()
    private var storage: [String: [TagTreeVisibleRow]] = [:]

    func rows(for key: String) -> [TagTreeVisibleRow]? {
        lock.lock()
        defer { lock.unlock() }
        return storage[key]
    }

    func store(_ rows: [TagTreeVisibleRow], for key: String) {
        lock.lock()
        storage[key] = rows
        lock.unlock()
    }
}

struct TagTreeIndex {
    let topLevelTags: [String]
    let defaultExpandedTags: Set<String>

    private let nodesByTag: [String: TagTree]
    private let parentTagByTag: [String: String]
    private let cacheSeed: String
    private let visibleRowsCache = TagTreeVisibleRowsCache()

    init(root: TagTree) {
        self.topLevelTags = root.children.map(\.tag)
        self.defaultExpandedTags = []

        var nodesByTag: [String: TagTree] = [:]
        var parentTagByTag: [String: String] = [:]
        var signature: [String] = []

        func index(nodes: [TagTree], parentTag: String?) {
            for node in nodes {
                nodesByTag[node.tag] = node
                signature.append("\(node.tag)#\(node.itemCount)#\(node.children.count)")

                if let parentTag {
                    parentTagByTag[node.tag] = parentTag
                }

                index(nodes: node.children, parentTag: node.tag)
            }
        }

        index(nodes: root.children, parentTag: nil)

        self.nodesByTag = nodesByTag
        self.parentTagByTag = parentTagByTag
        self.cacheSeed = signature.joined(separator: "|")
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
        let cacheKey = "\(cacheSeed)::\(expandedTags.sorted().joined(separator: ","))"
        if let cached = visibleRowsCache.rows(for: cacheKey) {
            return cached
        }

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
        visibleRowsCache.store(rows, for: cacheKey)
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
        VStack(alignment: .leading, spacing: 6) {
            ForEach(visibleRows) { row in
                TagTreeOutlineRow(
                    row: row,
                    isExpanded: expandedTags.contains(row.tag),
                    isSelected: selectedTag == row.tag,
                    onSelect: { onSelect(row.tag) },
                    onToggleExpanded: { toggleExpanded(for: row.tag) }
                )
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityIdentifier("workspace.tagTree.list")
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
    @Environment(\.colorScheme) private var colorScheme

    let row: TagTreeVisibleRow
    let isExpanded: Bool
    let isSelected: Bool
    let onSelect: () -> Void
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
                        .font(.caption.weight(.semibold))
                        .rotationEffect(.degrees(isExpanded ? 90 : 0))
                        .frame(width: 12, height: 12)
                }
                .buttonStyle(.plain)
                .accessibilityIdentifier("workspace.tagTree.disclosure.\(row.tag)")
            } else {
                Color.clear
                    .frame(width: 12, height: 12)
            }

            Button(action: onSelect) {
                HStack(spacing: 8) {
                    Text(row.label)
                        .lineLimit(1)
                        .foregroundStyle(WeimoTheme.foreground)

                    Spacer(minLength: 8)

                    Text("\(row.itemCount)")
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(WeimoTheme.secondaryText)
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 10)
                .frame(maxWidth: .infinity, minHeight: 36, alignment: .leading)
                .background(
                    RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .fill(
                            isSelected
                                ? WorkspaceJournalStyle.selectionFill(for: colorScheme)
                                : Color.clear
                        )
                )
                .overlay {
                    if isSelected {
                        RoundedRectangle(cornerRadius: 16, style: .continuous)
                            .strokeBorder(
                                WorkspaceJournalStyle.selectionStroke(for: colorScheme),
                                lineWidth: 1
                            )
                    }
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityIdentifier("workspace.tagTree.row.\(row.tag)")
            .accessibilityValue(isSelected ? "selected" : "unselected")
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
