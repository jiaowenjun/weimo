//
//  SessionStoreTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Testing
@testable import weimo

struct SessionStoreTests {
    @Test @MainActor func clearLoginErrorRemovesCurrentError() async {
        let suiteName = "SessionStoreTests.clearLoginErrorRemovesCurrentError"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage
        )

        await store.login(username: "", password: "")

        #expect(store.loginError == "请填写用户名")

        store.clearLoginError()

        #expect(store.loginError == nil)
        #expect(store.accessToken == nil)
        #expect(store.currentUser == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func restoreFailureClearsPersistedToken() async {
        let suiteName = "SessionStoreTests.restoreFailureClearsPersistedToken"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        tokenStorage.save(token: "persisted-token")

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            loginRequest: { _ in
                TokenResponse(token: "unused", tokenType: "bearer")
            },
            fetchCurrentUser: { _ in
                throw AuthHTTPError(statusCode: 401, data: Data())
            },
            fetchTagMeta: { _ in
                Issue.record("Restore should not fetch tag metadata after user lookup fails.")
                return TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
            }
        )

        await store.restoreSessionIfNeeded()

        #expect(store.didAttemptRestore)
        #expect(store.accessToken == nil)
        #expect(store.currentUser == nil)
        #expect(tokenStorage.loadToken() == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func mockAuthSkipsRestoreAndLeavesPersistedTokenUntouched() async {
        let suiteName = "SessionStoreTests.mockAuthSkipsRestoreAndLeavesPersistedTokenUntouched"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        tokenStorage.save(token: "persisted-token")

        let mockUser = CurrentUser(username: "weimo-ui-test", nickname: "测试用户")
        let store = SessionStore(
            configuration: AppConfiguration(
                apiBaseURL: AppConfiguration.defaultAPIBaseURL,
                usesMockAuthentication: true,
                mockUser: mockUser
            ),
            tokenStorage: tokenStorage,
            loginRequest: { _ in
                Issue.record("Mock auth should not call login.")
                return TokenResponse(token: "unexpected", tokenType: "bearer")
            },
            fetchCurrentUser: { _ in
                Issue.record("Mock auth should not fetch the current user.")
                return mockUser
            },
            fetchTagMeta: { _ in
                Issue.record("Mock auth should not fetch tag metadata.")
                return TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
            }
        )

        await store.restoreSessionIfNeeded()

        #expect(store.didAttemptRestore)
        #expect(store.accessToken == AppConfiguration.mockAccessToken)
        #expect(store.currentUser == mockUser)
        #expect(store.tagTreeRoots == TagTreeNode.sampleTree)
        #expect(tokenStorage.loadToken() == "persisted-token")

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func logoutClearsLoadedTagTreeState() async {
        let suiteName = "SessionStoreTests.logoutClearsLoadedTagTreeState"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let currentUser = CurrentUser(username: "tester", nickname: "测试用户")
        let tagMeta = TagTreeMetaDTO(
            label: "",
            tag: "",
            itemCount: 1,
            children: [
                TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: [])
            ]
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            loginRequest: { _ in
                TokenResponse(token: "persisted-token", tokenType: "bearer")
            },
            fetchCurrentUser: { _ in
                currentUser
            },
            fetchTagMeta: { _ in
                tagMeta
            }
        )

        await store.login(username: "tester", password: "secret")
        store.logout()

        #expect(store.accessToken == nil)
        #expect(store.currentUser == nil)
        #expect(store.tagTreeRoots.isEmpty)
        #expect(store.tagTreeError == nil)
        #expect(store.isLoadingTagTree == false)
        #expect(tokenStorage.loadToken() == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }
}

private func makeUserDefaults(suiteName: String) -> UserDefaults {
    guard let defaults = UserDefaults(suiteName: suiteName) else {
        fatalError("Failed to create UserDefaults suite for \(suiteName)")
    }

    defaults.removePersistentDomain(forName: suiteName)
    return defaults
}
