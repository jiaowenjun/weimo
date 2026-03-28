//
//  TagTreeNodeTests.swift
//  weimoTests
//
//  Created by 文均 on 2026/3/28.
//

import Foundation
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

    @Test func displaysOnlyLeafSegmentWithoutHashPrefix() {
        let tree = TagTreeNode.buildTree(from: [
            "写作",
            "方法",
            "方法/结构"
        ])

        #expect(tree.first?.displayTitle == "写作")
        #expect(tree.last?.displayTitle == "方法")
        #expect(tree.last?.children?.first?.displayTitle == "结构")
        #expect(tree.flatMap(\.flattenedDisplayTitles).allSatisfy { !$0.contains("#") })
    }

    @Test func decodesTagTreeMetaAndBuildsSidebarRootsFromRootChildren() throws {
        let json = """
        {
          "label": "",
          "tag": "",
          "item_count": 7,
          "children": [
            {
              "label": "写作空间",
              "tag": "写作",
              "item_count": 3,
              "children": []
            },
            {
              "label": "",
              "tag": "方法",
              "item_count": 4,
              "children": [
                {
                  "label": "结构化",
                  "tag": "方法/结构",
                  "item_count": 2,
                  "children": []
                }
              ]
            }
          ]
        }
        """

        let root = try JSONDecoder().decode(TagTreeMetaDTO.self, from: #require(json.data(using: .utf8)))
        let roots = TagTreeNode.sidebarRoots(from: root)

        #expect(root.itemCount == 7)
        #expect(roots.map(\.path) == ["写作", "方法"])
        #expect(roots.first?.label == "写作空间")
        #expect(roots.last?.label == "")
        #expect(roots.last?.children?.map(\.path) == ["方法/结构"])
        #expect(roots.last?.children?.first?.label == "结构化")
    }

    @Test func displayTitlePrefersTrimmedLabelThenFallsBackToLeafPath() {
        let labeledNode = TagTreeNode(path: "方法/结构", label: "  结构化  ")
        let fallbackNode = TagTreeNode(path: "方法/结构", label: "   ")

        #expect(labeledNode.displayTitle == "结构化")
        #expect(fallbackNode.displayTitle == "结构")
    }
}

private extension TagTreeNode {
    var flattenedDisplayTitles: [String] {
        [displayTitle] + (children?.flatMap(\.flattenedDisplayTitles) ?? [])
    }
}
