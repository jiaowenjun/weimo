//
//  TagTreeMetaDTO.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct TagTreeMetaDTO: Codable, Equatable, Sendable {
    let label: String
    let tag: String
    let itemCount: Int
    let children: [TagTreeMetaDTO]

    enum CodingKeys: String, CodingKey {
        case label
        case tag
        case itemCount = "item_count"
        case children
    }
}
