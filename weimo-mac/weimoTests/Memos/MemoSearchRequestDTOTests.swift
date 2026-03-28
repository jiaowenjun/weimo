//
//  MemoSearchRequestDTOTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Testing
@testable import weimo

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
}

private func encodedPayload(from request: MemoSearchRequestDTO) throws -> [String: Any] {
    let data = try JSONEncoder().encode(request)
    let jsonObject = try JSONSerialization.jsonObject(with: data)
    return try #require(jsonObject as? [String: Any])
}
