//
//  SessionTokenStorage.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

struct SessionTokenStorage {
    static let userDefaultsSuiteEnvironmentKey = "WEIMO_AUTH_USER_DEFAULTS_SUITE"

    private let userDefaults: UserDefaults
    private let key: String

    init(
        environment: [String: String] = ProcessInfo.processInfo.environment,
        userDefaults: UserDefaults? = nil,
        key: String = "weimo.auth.accessToken"
    ) {
        if let userDefaults {
            self.userDefaults = userDefaults
        } else if
            let suiteName = environment[Self.userDefaultsSuiteEnvironmentKey]?
                .trimmingCharacters(in: .whitespacesAndNewlines),
            !suiteName.isEmpty,
            let suiteDefaults = UserDefaults(suiteName: suiteName)
        {
            self.userDefaults = suiteDefaults
        } else {
            self.userDefaults = .standard
        }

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
