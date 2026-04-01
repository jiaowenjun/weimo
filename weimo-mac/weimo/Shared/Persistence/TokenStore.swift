import Foundation

protocol TokenStore: Sendable {
    func load() async -> String?
    func save(token: String) async
    func clear() async
}

actor InMemoryTokenStore: TokenStore {
    private var token: String?

    init(token: String? = nil) {
        self.token = token
    }

    func load() -> String? {
        token
    }

    func save(token: String) {
        self.token = token
    }

    func clear() {
        token = nil
    }
}
