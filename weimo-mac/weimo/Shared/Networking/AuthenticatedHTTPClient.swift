import Foundation

actor AuthenticatedHTTPClient {
    private let session: URLSession
    private let tokenStore: any TokenStore
    private let refreshCoordinator: TokenRefreshCoordinator

    init(session: URLSession, tokenStore: any TokenStore, refreshCoordinator: TokenRefreshCoordinator) {
        self.session = session
        self.tokenStore = tokenStore
        self.refreshCoordinator = refreshCoordinator
    }

    func send(_ request: URLRequest) async throws -> (Data, HTTPURLResponse) {
        var authedRequest = request
        if let token = await tokenStore.load() {
            authedRequest.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        }

        let (data, response) = try await session.data(for: authedRequest)

        guard let httpResponse = response as? HTTPURLResponse else {
            throw URLError(.badServerResponse)
        }

        guard httpResponse.statusCode == 401 else {
            return (data, httpResponse)
        }

        let newToken: String
        do {
            newToken = try await refreshCoordinator.refresh()
        } catch {
            throw AppError.unauthorized
        }

        var retryRequest = request
        retryRequest.setValue("Bearer \(newToken)", forHTTPHeaderField: "Authorization")

        let (retryData, retryResponse) = try await session.data(for: retryRequest)

        guard let retryHTTPResponse = retryResponse as? HTTPURLResponse else {
            throw URLError(.badServerResponse)
        }

        return (retryData, retryHTTPResponse)
    }
}
