//
//  MemoAPIClient.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

actor MemoAPIClient {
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

        encoder = JSONEncoder()
        decoder = JSONDecoder()
    }

    func searchMemos(
        token: String,
        pageSize: Int,
        tag: String? = nil,
        cursor: String? = nil
    ) async throws -> MemoSearchPageDTO {
        var request = URLRequest(url: baseURL.appending(path: "memo/search"))
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        request.httpBody = try encoder.encode(
            MemoSearchRequestDTO(pageSize: pageSize, tag: tag, cursor: cursor)
        )
        return try await send(request, as: MemoSearchPageDTO.self)
    }

    private func send<Response: Decodable>(
        _ request: URLRequest,
        as responseType: Response.Type
    ) async throws -> Response {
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
