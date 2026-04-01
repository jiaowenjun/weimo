//
//  LoginRequest.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct LoginRequest: Codable, Equatable, Sendable {
    let username: String
    let password: String
}
