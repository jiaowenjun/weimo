//
//  MemoSearchPageDTO.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct MemoSearchPageDTO: Decodable, Equatable, Sendable {
    let items: [MemoDTO]
    let nextCursor: String?
    let hasMore: Bool
    let totalCount: Int

    enum CodingKeys: String, CodingKey {
        case items
        case nextCursor = "next_cursor"
        case hasMore = "has_more"
        case totalCount = "total_count"
    }
}
