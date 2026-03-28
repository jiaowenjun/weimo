//
//  AuthAPIClient.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

actor AuthAPIClient {
    private let baseURL: URL
    private let session: URLSession
    private let encoder: JSONEncoder
    private let decoder: JSONDecoder

    init(baseURL: URL, session: URLSession? = nil) {
        self.baseURL = baseURL

        if let session {
            self.session = session
        } else {
            let configuration = URLSessionConfiguration.default
            configuration.httpCookieStorage = HTTPCookieStorage.shared
            configuration.httpShouldSetCookies = true
            self.session = URLSession(configuration: configuration)
        }

        self.encoder = JSONEncoder()
        self.decoder = JSONDecoder()
    }

    func login(_ requestBody: LoginRequest) async throws -> TokenResponse {
        var request = URLRequest(url: baseURL.appending(path: "auth/login"))
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try encoder.encode(requestBody)
        return try await send(request, as: TokenResponse.self)
    }

    func fetchCurrentUser(token: String) async throws -> CurrentUser {
        var request = URLRequest(url: baseURL.appending(path: "me"))
        request.httpMethod = "GET"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        return try await send(request, as: CurrentUser.self)
    }

    func fetchTagMeta(token: String) async throws -> TagTreeMetaDTO {
        var request = URLRequest(url: baseURL.appending(path: "tag/meta"))
        request.httpMethod = "GET"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        return try await send(request, as: TagTreeMetaDTO.self)
    }

    private func send<Response: Decodable>(_ request: URLRequest, as responseType: Response.Type) async throws -> Response {
        let (data, response) = try await session.data(for: request)

        guard let httpResponse = response as? HTTPURLResponse else {
            throw URLError(.badServerResponse)
        }

        guard 200..<300 ~= httpResponse.statusCode else {
            throw AuthHTTPError(statusCode: httpResponse.statusCode, data: data)
        }

        return try decoder.decode(responseType, from: data)
    }
}
