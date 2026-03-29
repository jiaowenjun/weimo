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
    static let mockAccessToken = "weimo-ui-test-token"

    static var defaultAPIBaseURL: URL {
        guard let url = URL(string: "https://weimo.ink/api") else {
            fatalError("Invalid default API base URL")
        }

        return url
    }

    let apiBaseURL: URL
    let usesMockAuthentication: Bool
    let mockUser: CurrentUser

    init(
        environment: [String: String] = ProcessInfo.processInfo.environment,
        infoDictionary: [String: Any] = Bundle.main.infoDictionary ?? [:],
        launchArguments: [String] = ProcessInfo.processInfo.arguments,
        apiBaseURL: URL? = nil,
        usesMockAuthentication: Bool? = nil,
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
        self.mockUser = mockUser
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
