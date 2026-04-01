import Foundation

actor TokenRefreshCoordinator {
    private let refreshURL: URL
    private let session: URLSession
    private let tokenStore: any TokenStore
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

        let refreshURL = self.refreshURL
        let session = self.session
        let tokenStore = self.tokenStore

        let task = Task {
            try await Self.performRefresh(
                refreshURL: refreshURL,
                session: session,
                tokenStore: tokenStore
            )
        }
        inFlightTask = task

        do {
            let token = try await task.value
            inFlightTask = nil
            return token
        } catch {
            inFlightTask = nil
            await tokenStore.clear()
            throw error
        }
    }

    private static func performRefresh(
        refreshURL: URL,
        session: URLSession,
        tokenStore: any TokenStore
    ) async throws -> String {
        var request = URLRequest(url: refreshURL)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Accept")

        let (data, response) = try await session.data(for: request)

        guard let httpResponse = response as? HTTPURLResponse,
              200..<300 ~= httpResponse.statusCode
        else {
            throw AppError.unauthorized
        }

        let tokenResponse = try JSONDecoder().decode(TokenResponse.self, from: data)
        await tokenStore.save(token: tokenResponse.token)
        return tokenResponse.token
    }
}
