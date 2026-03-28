//
//  MemoDTO.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

struct MemoDTO: Decodable, Equatable, Sendable {
    let id: Int
    let ctUTC: [Int]
    let mtUTC: [Int]
    let tags: [String]
    let content: String

    enum CodingKeys: String, CodingKey {
        case id
        case ctUTC = "ct_utc"
        case mtUTC = "mt_utc"
        case tags
        case content
    }
}
