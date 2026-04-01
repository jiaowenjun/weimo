//
//  TokenResponse.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct TokenResponse: Codable, Equatable, Sendable {
    let token: String
    let tokenType: String

    enum CodingKeys: String, CodingKey {
        case token
        case tokenType = "token_type"
    }
}
