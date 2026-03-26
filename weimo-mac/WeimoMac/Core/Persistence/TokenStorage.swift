import Foundation
import Security

protocol TokenPersisting {
    func loadAccessToken() -> String?
    func saveAccessToken(_ token: String) throws
    func clearAccessToken() throws
}

enum TokenStorageError: Error {
    case unexpectedStatus(OSStatus)
}

final class KeychainTokenStorage: TokenPersisting {
    private let service = "weimo.mac"
    private let account = "accessToken"

    func loadAccessToken() -> String? {
        var query = baseQuery
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne

        var item: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &item)

        guard status != errSecItemNotFound else { return nil }
        guard status == errSecSuccess else { return nil }
        guard let data = item as? Data else { return nil }

        return String(data: data, encoding: .utf8)
    }

    func saveAccessToken(_ token: String) throws {
        let data = Data(token.utf8)
        let updateStatus = SecItemUpdate(
            baseQuery as CFDictionary,
            [kSecValueData as String: data] as CFDictionary
        )

        if updateStatus == errSecSuccess {
            return
        }

        if updateStatus == errSecItemNotFound {
            var query = baseQuery
            query[kSecValueData as String] = data
            let addStatus = SecItemAdd(query as CFDictionary, nil)
            guard addStatus == errSecSuccess else {
                throw TokenStorageError.unexpectedStatus(addStatus)
            }
            return
        }

        throw TokenStorageError.unexpectedStatus(updateStatus)
    }

    func clearAccessToken() throws {
        let status = SecItemDelete(baseQuery as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw TokenStorageError.unexpectedStatus(status)
        }
    }

    private var baseQuery: [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
    }
}

final class InMemoryTokenStorage: TokenPersisting {
    private var token: String?

    init(token: String? = nil) {
        self.token = token
    }

    func loadAccessToken() -> String? {
        token
    }

    func saveAccessToken(_ token: String) throws {
        self.token = token
    }

    func clearAccessToken() throws {
        token = nil
    }
}

@MainActor
final class SessionStore: ObservableObject {
    @Published private(set) var accessToken: String?

    var isAuthenticated: Bool {
        accessToken?.isEmpty == false
    }

    private let storage: TokenPersisting

    init(storage: TokenPersisting = KeychainTokenStorage()) {
        self.storage = storage
        self.accessToken = storage.loadAccessToken()
    }

    func setAccessToken(_ token: String?) {
        accessToken = token

        do {
            if let token {
                try storage.saveAccessToken(token)
            } else {
                try storage.clearAccessToken()
            }
        } catch {
            #if DEBUG
            print("Session token persistence failed: \(error)")
            #endif
        }
    }

    func clear() {
        setAccessToken(nil)
    }
}
