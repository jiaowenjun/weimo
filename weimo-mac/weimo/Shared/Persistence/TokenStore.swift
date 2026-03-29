import Foundation

protocol TokenStore: AnyObject, Sendable {
    func load() -> String?
    func save(token: String)
    func clear()
}

final class InMemoryTokenStore: TokenStore, @unchecked Sendable {
    private var token: String?
    private let lock = NSLock()

    init(token: String? = nil) {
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
