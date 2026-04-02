import Foundation
import Testing
@testable import weimo

struct AppSessionStoreTests {
    @Test @MainActor func restoreWithSavedTokenSetsCurrentUser() async {
        let user = CurrentUser(username: "tester", nickname: "测试")
        let tokenStore = InMemoryTokenStore(token: "saved-token")
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: StubUserService(user: user)
        )

        await store.restoreSessionIfNeeded()

        #expect(store.didAttemptRestore)
        #expect(store.currentUser == user)
        #expect(store.isRestoringSession == false)
    }

    @Test @MainActor func restoreWithNoSavedTokenStaysNil() async {
        let tokenStore = InMemoryTokenStore()
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: StubUserService(user: CurrentUser(username: "x", nickname: ""))
        )

        await store.restoreSessionIfNeeded()

        #expect(store.didAttemptRestore)
        #expect(store.currentUser == nil)
    }

    @Test @MainActor func restoreFailureClearsPersistedToken() async {
        let tokenStore = InMemoryTokenStore(token: "stale-token")
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: FailingUserService()
        )

        await store.restoreSessionIfNeeded()

        let currentUser = store.currentUser
        #expect(store.didAttemptRestore)
        if currentUser != nil {
            Issue.record("Expected currentUser to be nil after restore failure")
        }
        let savedToken = await tokenStore.load()
        #expect(savedToken == nil)
    }

    @Test @MainActor func multipleRestoresAreIdempotent() async {
        let tokenStore = InMemoryTokenStore(token: "token")
        let counter = CallCounter()
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: CountingUserService(
                user: CurrentUser(username: "u", nickname: ""),
                counter: counter
            )
        )

        await store.restoreSessionIfNeeded()
        await store.restoreSessionIfNeeded()

        let restoreCount = await counter.count
        #expect(restoreCount == 1)
    }

    @Test @MainActor func completeLoginSavesTokenAndSetsUser() async throws {
        let user = CurrentUser(username: "logged-in", nickname: "用户")
        let tokenStore = InMemoryTokenStore()
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: StubUserService(user: user)
        )

        try await store.completeLogin(token: "new-token")

        let currentUser = store.currentUser
        if currentUser != user {
            Issue.record("Expected currentUser to match the fetched user")
        }
        let savedToken = await tokenStore.load()
        #expect(savedToken == "new-token")
    }

    @Test @MainActor func completeLoginClearsTokenOnFailure() async {
        let tokenStore = InMemoryTokenStore()
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: FailingUserService()
        )

        do {
            try await store.completeLogin(token: "bad-token")
            Issue.record("Expected error")
        } catch {
            let savedToken = await tokenStore.load()
            let currentUser = store.currentUser
            #expect(savedToken == nil)
            if currentUser != nil {
                Issue.record("Expected currentUser to be nil after failed login")
            }
        }
    }

    @Test @MainActor func logoutClearsState() async throws {
        let tokenStore = InMemoryTokenStore()
        let user = CurrentUser(username: "u", nickname: "n")
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: StubUserService(user: user)
        )

        try await store.completeLogin(token: "token")
        let loggedInUser = store.currentUser
        if loggedInUser == nil {
            Issue.record("Expected currentUser to be set after login")
        }

        await store.logout()

        let currentUser = store.currentUser
        if currentUser != nil {
            Issue.record("Expected currentUser to be nil after logout")
        }
        let savedToken = await tokenStore.load()
        #expect(savedToken == nil)
    }

    @Test @MainActor func handleAuthFailureClearsState() async throws {
        let tokenStore = InMemoryTokenStore()
        let user = CurrentUser(username: "u", nickname: "n")
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: StubUserService(user: user)
        )

        try await store.completeLogin(token: "token")
        await store.handleAuthFailure()

        let currentUser = store.currentUser
        if currentUser != nil {
            Issue.record("Expected currentUser to be nil after auth failure")
        }
        let savedToken = await tokenStore.load()
        #expect(savedToken == nil)
    }
}

private struct StubUserService: UserService {
    let user: CurrentUser
    func fetchCurrentUser() async throws -> CurrentUser { user }
    func fetchStats() async throws -> WorkspaceStats {
        WorkspaceStats(noteCount: 0, tagCount: 0, wordCount: 0, dailyNoteCount: [])
    }
}

private struct FailingUserService: UserService {
    func fetchCurrentUser() async throws -> CurrentUser {
        throw AppError.unauthorized
    }

    func fetchStats() async throws -> WorkspaceStats {
        throw AppError.unauthorized
    }
}

private actor CallCounter {
    private(set) var count = 0
    func increment() { count += 1 }
}

private struct CountingUserService: UserService {
    let user: CurrentUser
    let counter: CallCounter
    func fetchCurrentUser() async throws -> CurrentUser {
        await counter.increment()
        return user
    }

    func fetchStats() async throws -> WorkspaceStats {
        WorkspaceStats(noteCount: 0, tagCount: 0, wordCount: 0, dailyNoteCount: [])
    }
}
