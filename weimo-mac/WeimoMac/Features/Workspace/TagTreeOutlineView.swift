import Foundation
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
    private let cacheSeed: String

    private static var visibleRowsCache: [String: [TagTreeVisibleRow]] = [:]
    private static let cacheLock = NSLock()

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
        if let cached = Self.cachedRows(for: cacheKey) {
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
        Self.store(rows: rows, for: cacheKey)
        return rows
    }

    private static func cachedRows(for key: String) -> [TagTreeVisibleRow]? {
        cacheLock.lock()
        defer { cacheLock.unlock() }
        return visibleRowsCache[key]
    }

    private static func store(rows: [TagTreeVisibleRow], for key: String) {
        cacheLock.lock()
        visibleRowsCache[key] = rows
        cacheLock.unlock()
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

    private var selectionBinding: Binding<String?> {
        Binding(
            get: { selectedTag.isEmpty ? nil : selectedTag },
            set: { onSelect($0 ?? "") }
        )
    }

    var body: some View {
        List(selection: selectionBinding) {
            ForEach(visibleRows) { row in
                TagTreeOutlineRow(
                    row: row,
                    isExpanded: expandedTags.contains(row.tag),
                    isSelected: selectedTag == row.tag,
                    onToggleExpanded: { toggleExpanded(for: row.tag) }
                )
                .tag(row.tag)
                .accessibilityIdentifier("workspace.tagTree.row.\(row.tag)")
            }
        }
        .listStyle(.sidebar)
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

            Text(row.label)
                .lineLimit(1)

            Spacer(minLength: 8)

            Text("\(row.itemCount)")
                .font(.caption.monospacedDigit())
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, minHeight: 24, alignment: .leading)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .accessibilityValue(isSelected ? "selected" : "unselected")
    }
}
