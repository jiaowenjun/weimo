//
//  MemoSearchRequestDTOTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Testing
@testable import weimo

@MainActor
struct MemoSearchRequestDTOTests {
    @Test func omitsBlankTagFromEncodedPayload() throws {
        let payload = try encodedPayload(from: MemoSearchRequestDTO(pageSize: 8, tag: " \n "))

        #expect(payload["page_size"] as? Int == 8)
        #expect(payload["tag"] == nil)
    }

    @Test func encodesTrimmedTagAlongsidePageSize() throws {
        let payload = try encodedPayload(from: MemoSearchRequestDTO(pageSize: 8, tag: " 写作/结构 "))

        #expect(payload["page_size"] as? Int == 8)
        #expect(payload["tag"] as? String == "写作/结构")
    }

    @Test func omitsBlankCursorFromEncodedPayload() throws {
        let payload = try encodedPayload(
            from: MemoSearchRequestDTO(pageSize: 8, tag: "写作", cursor: " \n ")
        )

        #expect(payload["page_size"] as? Int == 8)
        #expect(payload["tag"] as? String == "写作")
        #expect(payload["cursor"] == nil)
    }

    @Test func encodesTrimmedCursorAlongsideTagAndPageSize() throws {
        let payload = try encodedPayload(
            from: MemoSearchRequestDTO(pageSize: 8, tag: " 写作/结构 ", cursor: " next-page ")
        )

        #expect(payload["page_size"] as? Int == 8)
        #expect(payload["tag"] as? String == "写作/结构")
        #expect(payload["cursor"] as? String == "next-page")
    }

    @Test func encodesCreatedAtFilterUsingBackendShape() throws {
        let payload = try encodedPayload(
            from: MemoSearchRequestDTO(
                pageSize: 8,
                tag: "写作",
                createdAt: .day(year: 2026, month: 4, day: 2)
            )
        )

        #expect(payload["page_size"] as? Int == 8)
        #expect(payload["tag"] as? String == "写作")

        let createdAt = try #require(payload["created_at"] as? [String: Any])
        #expect(createdAt["kind"] as? String == "day")
        #expect(createdAt["year"] as? Int == 2026)
        #expect(createdAt["month"] as? Int == 4)
        #expect(createdAt["day"] as? Int == 2)
    }
}

@MainActor
private func encodedPayload(from request: MemoSearchRequestDTO) throws -> [String: Any] {
    let data = try JSONEncoder().encode(request)
    let jsonObject = try JSONSerialization.jsonObject(with: data)
    return try #require(jsonObject as? [String: Any])
}
