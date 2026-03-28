//
//  MemoSearchRequestDTO.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

struct MemoSearchRequestDTO: Encodable, Equatable, Sendable {
    let pageSize: Int?
    let tag: String?

    init(pageSize: Int? = nil, tag: String? = nil) {
        self.pageSize = pageSize
        self.tag = tag
    }

    enum CodingKeys: String, CodingKey {
        case pageSize = "page_size"
        case tag
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encodeIfPresent(pageSize, forKey: .pageSize)

        let trimmedTag = tag?.trimmingCharacters(in: .whitespacesAndNewlines)
        if let trimmedTag, !trimmedTag.isEmpty {
            try container.encode(trimmedTag, forKey: .tag)
        }
    }
}
