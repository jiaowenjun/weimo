import Foundation

actor TokenRefreshCoordinator {
    private let refreshURL: URL
    private let session: URLSession
    private let tokenStore: any TokenStore
    private let decoder = JSONDecoder()
    private var inFlightTask: Task<String, any Error>?

    init(baseURL: URL, session: URLSession, tokenStore: any TokenStore) {
        self.refreshURL = baseURL.appending(path: "auth/refresh")
        self.session = session
        self.tokenStore = tokenStore
    }

    func refresh() async throws -> String {
        if let task = inFlightTask {
            return try await task.value
        }

        let task = Task {
            try await performRefresh()
        }
        inFlightTask = task

        do {
            let token = try await task.value
            inFlightTask = nil
            return token
        } catch {
            inFlightTask = nil
            tokenStore.clear()
            throw error
        }
    }

    private func performRefresh() async throws -> String {
        var request = URLRequest(url: refreshURL)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Accept")

        let (data, response) = try await session.data(for: request)

        guard let httpResponse = response as? HTTPURLResponse,
              200..<300 ~= httpResponse.statusCode
        else {
            throw AppError.unauthorized
        }

        let tokenResponse = try decoder.decode(TokenResponse.self, from: data)
        tokenStore.save(token: tokenResponse.token)
        return tokenResponse.token
    }
}
