//
//  AuthHTTPError.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

struct AuthHTTPError: Error, Equatable {
    let statusCode: Int
    let data: Data
}
