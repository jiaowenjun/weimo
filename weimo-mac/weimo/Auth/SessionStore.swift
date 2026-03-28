//
//  SessionStore.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Observation

@MainActor
@Observable
final class SessionStore {
    var accessToken: String?
    var currentUser: CurrentUser?
    var isLoggingIn = false
    var isRestoringSession = false
    var loginError: String?
    var didAttemptRestore: Bool

    @ObservationIgnored private let configuration: AppConfiguration
    @ObservationIgnored private let tokenStorage: SessionTokenStorage
    @ObservationIgnored private let loginRequest: (LoginRequest) async throws -> TokenResponse
    @ObservationIgnored private let fetchCurrentUser: (String) async throws -> CurrentUser

    init(
        configuration: AppConfiguration = AppConfiguration(),
        tokenStorage: SessionTokenStorage = SessionTokenStorage(),
        loginRequest: ((LoginRequest) async throws -> TokenResponse)? = nil,
        fetchCurrentUser: ((String) async throws -> CurrentUser)? = nil
    ) {
        self.configuration = configuration
        self.tokenStorage = tokenStorage

        let apiClient = AuthAPIClient(baseURL: configuration.apiBaseURL)
        self.loginRequest = loginRequest ?? { request in
            try await apiClient.login(request)
        }
        self.fetchCurrentUser = fetchCurrentUser ?? { token in
            try await apiClient.fetchCurrentUser(token: token)
        }

        if configuration.usesMockAuthentication {
            accessToken = AppConfiguration.mockAccessToken
            currentUser = configuration.mockUser
            didAttemptRestore = true
        } else {
            didAttemptRestore = false
        }
    }

    func login(username: String, password: String) async {
        guard !isLoggingIn else {
            return
        }

        didAttemptRestore = true
        loginError = nil

        let trimmedUsername = username.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedUsername.isEmpty else {
            loginError = "请填写用户名"
            return
        }

        guard !password.isEmpty else {
            loginError = "请填写密码"
            return
        }

        isLoggingIn = true
        defer { isLoggingIn = false }

        do {
            let tokenResponse = try await loginRequest(
                LoginRequest(username: trimmedUsername, password: password)
            )
            let user = try await fetchCurrentUser(tokenResponse.token)
            accessToken = tokenResponse.token
            currentUser = user
            persistTokenIfNeeded(tokenResponse.token)
        } catch {
            clearAuthenticationState(shouldClearPersistedToken: shouldUsePersistentStorage)
            loginError = authUserMessage(from: error, fallback: "登录失败")
        }
    }

    func logout() {
        clearAuthenticationState(shouldClearPersistedToken: shouldUsePersistentStorage)
        loginError = nil
    }

    func restoreSessionIfNeeded() async {
        guard !didAttemptRestore else {
            return
        }

        didAttemptRestore = true
        loginError = nil

        guard shouldUsePersistentStorage, let token = tokenStorage.loadToken() else {
            return
        }

        isRestoringSession = true
        defer { isRestoringSession = false }

        do {
            let user = try await fetchCurrentUser(token)
            accessToken = token
            currentUser = user
        } catch {
            clearAuthenticationState(shouldClearPersistedToken: true)
        }
    }

    private var shouldUsePersistentStorage: Bool {
        !configuration.usesMockAuthentication
    }

    private func persistTokenIfNeeded(_ token: String) {
        guard shouldUsePersistentStorage else {
            return
        }

        tokenStorage.save(token: token)
    }

    private func clearAuthenticationState(shouldClearPersistedToken: Bool) {
        accessToken = nil
        currentUser = nil

        guard shouldClearPersistedToken else {
            return
        }

        tokenStorage.clear()
    }
}
