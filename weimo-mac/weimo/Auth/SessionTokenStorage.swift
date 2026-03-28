//
//  SessionTokenStorage.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

struct SessionTokenStorage {
    private let userDefaults: UserDefaults
    private let key: String

    init(userDefaults: UserDefaults = .standard, key: String = "weimo.auth.accessToken") {
        self.userDefaults = userDefaults
        self.key = key
    }

    func loadToken() -> String? {
        guard let token = userDefaults.string(forKey: key) else {
            return nil
        }

        let trimmedToken = token.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmedToken.isEmpty ? nil : trimmedToken
    }

    func save(token: String) {
        userDefaults.set(token, forKey: key)
    }

    func clear() {
        userDefaults.removeObject(forKey: key)
    }
}
