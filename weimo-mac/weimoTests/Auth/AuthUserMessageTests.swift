//
//  AuthUserMessageTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Testing
@testable import weimo

struct AuthUserMessageTests {
    @Test func prefersErrorFieldOverMessageField() throws {
        let payload = try encode(APIErrorResponse(error: "服务端 error", message: "message 字段"))
        let error = AuthHTTPError(statusCode: 400, data: payload)

        #expect(authUserMessage(from: error, fallback: "登录失败") == "服务端 error")
    }

    @Test func fallsBackToMessageFieldWhenErrorFieldIsMissing() throws {
        let payload = try encode(APIErrorResponse(error: nil, message: "message 字段"))
        let error = AuthHTTPError(statusCode: 400, data: payload)

        #expect(authUserMessage(from: error, fallback: "登录失败") == "message 字段")
    }

    @Test func usesStatusCodeFallbackWhenPayloadIsEmpty() {
        let error = AuthHTTPError(statusCode: 401, data: Data())

        #expect(authUserMessage(from: error, fallback: "登录失败") == "未授权，请重新登录")
    }

    @Test func usesNetworkFallbackForConnectivityErrors() {
        let error = URLError(.notConnectedToInternet)

        #expect(authUserMessage(from: error, fallback: "登录失败") == "网络不可用，请检查连接")
    }
}

private func encode<Value: Encodable>(_ value: Value) throws -> Data {
    try JSONEncoder().encode(value)
}
