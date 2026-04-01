//
//  TagTreeNode.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import Foundation

nonisolated struct TagTreeNode: Identifiable, Equatable, Sendable {
    let path: String
    let label: String?
    let children: [TagTreeNode]?

    var id: String { path }

    var displayTitle: String {
        let trimmedLabel = label?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if !trimmedLabel.isEmpty {
            return trimmedLabel
        }

        return path.split(separator: "/").last.map(String.init) ?? path
    }

    init(path: String, label: String? = nil, children: [TagTreeNode]? = nil) {
        self.path = path
        self.label = label
        self.children = children
    }
}

extension TagTreeNode {
    static let sampleTree = buildTree(from: [
        "写作",
        "方法",
        "方法/结构"
    ])

    static func buildTree(from paths: [String]) -> [TagTreeNode] {
        buildTree(from: uniquePaths(in: paths), depth: 0, prefix: [])
    }

    static func sidebarRoots(from root: TagTreeMetaDTO) -> [TagTreeNode] {
        root.children.map { meta in
            TagTreeNode(meta: meta)
        }
    }

    private static func uniquePaths(in paths: [String]) -> [String] {
        var uniquePaths: [String] = []

        for path in paths where !uniquePaths.contains(path) {
            uniquePaths.append(path)
        }

        return uniquePaths
    }

    // Build a stable tree from slash-delimited tag paths while preserving input order.
    private static func buildTree(
        from paths: [String],
        depth: Int,
        prefix: [String]
    ) -> [TagTreeNode] {
        var orderedComponents: [String] = []

        for path in paths {
            let components = path.split(separator: "/").map(String.init)

            guard depth < components.count else {
                continue
            }

            let component = components[depth]

            if !orderedComponents.contains(component) {
                orderedComponents.append(component)
            }
        }

        return orderedComponents.map { component in
            let currentPrefix = prefix + [component]
            let currentPath = currentPrefix.joined(separator: "/")

            let childPaths = paths.filter { path in
                let components = path.split(separator: "/").map(String.init)

                guard components.count > depth + 1 else {
                    return false
                }

                return Array(components.prefix(depth + 1)) == currentPrefix
            }

            let childNodes = buildTree(
                from: childPaths,
                depth: depth + 1,
                prefix: currentPrefix
            )

            return TagTreeNode(
                path: currentPath,
                children: childNodes.isEmpty ? nil : childNodes
            )
        }
    }

    private init(meta: TagTreeMetaDTO) {
        path = meta.tag
        label = meta.label

        let childNodes = meta.children.map { child in
            TagTreeNode(meta: child)
        }
        children = childNodes.isEmpty ? nil : childNodes
    }
}
