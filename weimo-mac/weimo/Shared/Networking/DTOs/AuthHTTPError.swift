//
//  AuthHTTPError.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

nonisolated struct AuthHTTPError: Error, Equatable, Sendable {
    let statusCode: Int
    let data: Data
}
