import Foundation
import Testing
@testable import weimo

struct LoginStoreTests {
    @Test @MainActor func emptyUsernameShowsValidationError() async {
        let store = makeLoginStore()
        store.username = "  "
        store.password = "secret"

        await store.login()

        #expect(store.error == .validationFailed(message: "请填写用户名"))
        #expect(store.isSubmitting == false)
    }

    @Test @MainActor func emptyPasswordShowsValidationError() async {
        let store = makeLoginStore()
        store.username = "user"
        store.password = ""

        await store.login()

        #expect(store.error == .validationFailed(message: "请填写密码"))
    }

    @Test @MainActor func successfulLoginDelegatesToSessionStore() async {
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        let store = LoginStore(
            authService: StubAuthService(),
            sessionStore: sessionStore
        )
        store.username = "user"
        store.password = "pass"

        await store.login()

        #expect(store.error == nil)
        #expect(store.isSubmitting == false)
        #expect(sessionStore.currentUser != nil)
    }

    @Test @MainActor func loginFailureSetsError() async {
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        let store = LoginStore(
            authService: FailingAuthService(),
            sessionStore: sessionStore
        )
        store.username = "user"
        store.password = "pass"

        await store.login()

        #expect(store.error != nil)
        #expect(store.isSubmitting == false)
        #expect(sessionStore.currentUser == nil)
    }

    @Test @MainActor func clearErrorRemovesCurrentError() async {
        let store = makeLoginStore()
        store.username = ""
        store.password = ""

        await store.login()
        #expect(store.error != nil)

        store.clearError()
        #expect(store.error == nil)
    }

    @MainActor
    private func makeLoginStore() -> LoginStore {
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        return LoginStore(
            authService: StubAuthService(),
            sessionStore: sessionStore
        )
    }
}

private struct StubAuthService: AuthService {
    func register(_ request: RegisterRequest) async throws -> CurrentUser {
        CurrentUser(username: request.username, nickname: request.nickname ?? request.username)
    }

    func login(_ request: LoginRequest) async throws -> TokenResponse {
        TokenResponse(token: "test-token", tokenType: "bearer")
    }
}

private struct FailingAuthService: AuthService {
    func register(_ request: RegisterRequest) async throws -> CurrentUser {
        throw URLError(.cannotConnectToHost)
    }

    func login(_ request: LoginRequest) async throws -> TokenResponse {
        throw URLError(.cannotConnectToHost)
    }
}

private struct StubUserService: UserService {
    func fetchCurrentUser() async throws -> CurrentUser {
        CurrentUser(username: "test-user", nickname: "测试")
    }

    func fetchStats() async throws -> WorkspaceStats {
        WorkspaceStats(noteCount: 0, tagCount: 0, wordCount: 0, dailyNoteCount: [])
    }
}
