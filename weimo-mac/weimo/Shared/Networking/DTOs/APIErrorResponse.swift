//
//  APIErrorResponse.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct APIErrorResponse: Codable, Equatable, Sendable {
    let error: String?
    let message: String?
}
