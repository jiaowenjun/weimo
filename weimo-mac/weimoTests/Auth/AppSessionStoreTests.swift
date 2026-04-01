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

        #expect(store.didAttemptRestore)
        #expect(store.currentUser == nil)
        #expect(await tokenStore.load() == nil)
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

        #expect(await counter.count == 1)
    }

    @Test @MainActor func completeLoginSavesTokenAndSetsUser() async throws {
        let user = CurrentUser(username: "logged-in", nickname: "用户")
        let tokenStore = InMemoryTokenStore()
        let store = AppSessionStore(
            tokenStore: tokenStore,
            userService: StubUserService(user: user)
        )

        try await store.completeLogin(token: "new-token")

        #expect(store.currentUser == user)
        #expect(await tokenStore.load() == "new-token")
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
            #expect(await tokenStore.load() == nil)
            #expect(store.currentUser == nil)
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
        #expect(store.currentUser != nil)

        await store.logout()

        #expect(store.currentUser == nil)
        #expect(await tokenStore.load() == nil)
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

        #expect(store.currentUser == nil)
        #expect(await tokenStore.load() == nil)
    }
}

private struct StubUserService: UserService {
    let user: CurrentUser
    func fetchCurrentUser() async throws -> CurrentUser { user }
}

private struct FailingUserService: UserService {
    func fetchCurrentUser() async throws -> CurrentUser {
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
}
