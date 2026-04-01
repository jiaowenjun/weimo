//
//  CurrentUser.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct CurrentUser: Codable, Equatable, Sendable {
    let username: String
    let nickname: String

    var displayName: String {
        let trimmedNickname = nickname.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmedNickname.isEmpty ? username : trimmedNickname
    }
}
