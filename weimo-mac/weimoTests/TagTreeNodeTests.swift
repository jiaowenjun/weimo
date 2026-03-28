//
//  TagTreeNodeTests.swift
//  weimoTests
//
//  Created by 文均 on 2026/3/28.
//

import Testing
@testable import weimo

struct TagTreeNodeTests {
    @Test func buildsHierarchyFromSlashDelimitedTags() {
        let tree = TagTreeNode.buildTree(from: [
            "写作",
            "方法",
            "方法/结构"
        ])

        #expect(tree.map(\.path) == ["写作", "方法"])
        #expect(tree.first?.children == nil)
        #expect(tree.last?.children?.map(\.path) == ["方法/结构"])
    }
}
