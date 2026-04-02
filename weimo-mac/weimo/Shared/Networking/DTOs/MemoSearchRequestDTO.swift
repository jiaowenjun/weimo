import Foundation

nonisolated struct MemoTextFilter: Encodable, Equatable, Sendable {
    let contains: String
}

nonisolated struct MemoSearchRequestDTO: Encodable, Equatable, Sendable {
    let pageSize: Int?
    let tag: String?
    let createdAt: MemoDateFilter?
    let cursor: String?
    let text: MemoTextFilter?

    init(
        pageSize: Int? = nil,
        tag: String? = nil,
        createdAt: MemoDateFilter? = nil,
        cursor: String? = nil,
        text: MemoTextFilter? = nil
    ) {
        self.pageSize = pageSize
        self.tag = tag
        self.createdAt = createdAt
        self.cursor = cursor
        self.text = text
    }

    enum CodingKeys: String, CodingKey {
        case pageSize = "page_size"
        case tag
        case createdAt = "created_at"
        case cursor
        case text
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encodeIfPresent(pageSize, forKey: .pageSize)

        let trimmedTag = tag?.trimmingCharacters(in: .whitespacesAndNewlines)
        if let trimmedTag, !trimmedTag.isEmpty {
            try container.encode(trimmedTag, forKey: .tag)
        }

        try container.encodeIfPresent(createdAt, forKey: .createdAt)

        let trimmedCursor = cursor?.trimmingCharacters(in: .whitespacesAndNewlines)
        if let trimmedCursor, !trimmedCursor.isEmpty {
            try container.encode(trimmedCursor, forKey: .cursor)
        }

        if let text, !text.contains.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            try container.encode(text, forKey: .text)
        }
    }
}
