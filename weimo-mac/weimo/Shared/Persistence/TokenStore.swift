import Foundation

protocol TokenStore: Sendable {
    func load() async -> String?
    func save(token: String) async
    func clear() async
}

nonisolated final class InMemoryTokenStore: TokenStore, @unchecked Sendable {
    private var token: String?
    private let lock = NSLock()

    nonisolated init(token: String? = nil) {
        self.token = token
    }

    func load() -> String? {
        lock.withLock { token }
    }

    func save(token: String) {
        lock.withLock { self.token = token }
    }

    func clear() {
        lock.withLock { token = nil }
    }
}
