//
//  AppConfiguration.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

struct AppConfiguration {
    static let apiBaseURLInfoKey = "WEIMO_API_BASE_URL"
    static let apiBaseURLEnvironmentKey = "WEIMO_API_BASE_URL"
    static let uiTestMockAuthArgument = "-WeimoUITestMockAuth"
    static let mockAuthEnvironmentKey = "WEIMO_UI_TEST_MOCK_AUTH"
    static let tokenStoreNamespaceEnvironmentKey = "WEIMO_AUTH_USER_DEFAULTS_SUITE"
    static let mockAccessToken = "weimo-ui-test-token"
    static let defaultTokenStoreService = "com.jwj.weimo"
    static let defaultTokenStoreAccount = "accessToken"

    static var defaultAPIBaseURL: URL {
        guard let url = URL(string: "http://127.0.0.1:8000") else {
            fatalError("Invalid default API base URL")
        }

        return url
    }

    let apiBaseURL: URL
    let usesMockAuthentication: Bool
    let tokenStoreNamespace: String?
    let mockUser: CurrentUser

    init(
        environment: [String: String] = ProcessInfo.processInfo.environment,
        infoDictionary: [String: Any] = Bundle.main.infoDictionary ?? [:],
        launchArguments: [String] = ProcessInfo.processInfo.arguments,
        apiBaseURL: URL? = nil,
        usesMockAuthentication: Bool? = nil,
        tokenStoreNamespace: String? = nil,
        mockUser: CurrentUser = CurrentUser(username: "weimo-ui-test", nickname: "测试用户")
    ) {
        self.apiBaseURL = apiBaseURL ?? Self.resolveAPIBaseURL(
            environment: environment,
            infoDictionary: infoDictionary
        )
        self.usesMockAuthentication = usesMockAuthentication ?? Self.resolveMockAuthentication(
            environment: environment,
            launchArguments: launchArguments
        )
        self.tokenStoreNamespace = tokenStoreNamespace ?? Self.resolveTokenStoreNamespace(
            environment: environment
        )
        self.mockUser = mockUser
    }

    var tokenStoreService: String {
        guard let tokenStoreNamespace else {
            return Self.defaultTokenStoreService
        }

        return "\(Self.defaultTokenStoreService).\(tokenStoreNamespace)"
    }

    var tokenStoreAccount: String {
        Self.defaultTokenStoreAccount
    }

    private static func resolveAPIBaseURL(
        environment: [String: String],
        infoDictionary: [String: Any]
    ) -> URL {
        if let environmentURL = validURL(from: environment[apiBaseURLEnvironmentKey]) {
            return environmentURL
        }

        if let infoDictionaryURL = validURL(from: infoDictionary[apiBaseURLInfoKey] as? String) {
            return infoDictionaryURL
        }

        return defaultAPIBaseURL
    }

    private static func validURL(from candidate: String?) -> URL? {
        guard let candidate else {
            return nil
        }

        let trimmedCandidate = candidate.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedCandidate.isEmpty else {
            return nil
        }

        return URL(string: trimmedCandidate)
    }

    private static func resolveMockAuthentication(
        environment: [String: String],
        launchArguments: [String]
    ) -> Bool {
        if isEnabled(environment[mockAuthEnvironmentKey]) {
            return true
        }

        return launchArguments.contains(uiTestMockAuthArgument)
    }

    private static func resolveTokenStoreNamespace(
        environment: [String: String]
    ) -> String? {
        normalizedValue(from: environment[tokenStoreNamespaceEnvironmentKey])
    }

    private static func normalizedValue(from candidate: String?) -> String? {
        guard let candidate else {
            return nil
        }

        let trimmedCandidate = candidate.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmedCandidate.isEmpty ? nil : trimmedCandidate
    }

    private static func isEnabled(_ candidate: String?) -> Bool {
        guard let candidate else {
            return false
        }

        switch candidate.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "1", "true", "yes":
            return true
        default:
            return false
        }
    }
}
