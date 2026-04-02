import Foundation
import Testing
@testable import weimo

struct RegisterStoreTests {
    @Test @MainActor func emptyUsernameShowsValidationError() async {
        let store = makeRegisterStore()
        store.username = "  "
        store.nickname = "测试"
        store.password = "secret"

        await store.register()

        #expect(store.error == .validationFailed(message: "请填写用户名"))
        #expect(store.isSubmitting == false)
    }

    @Test @MainActor func emptyPasswordShowsValidationError() async {
        let store = makeRegisterStore()
        store.username = "user"
        store.password = ""

        await store.register()

        #expect(store.error == .validationFailed(message: "请填写密码"))
    }

    @Test @MainActor func successfulRegisterCreatesAccountAndCompletesSession() async {
        let authService = RecordingAuthService()
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        let store = RegisterStore(
            authService: authService,
            sessionStore: sessionStore
        )
        store.username = " new-user "
        store.nickname = "  新用户  "
        store.password = "pass"

        await store.register()

        #expect(store.error == nil)
        #expect(store.isSubmitting == false)
        #expect(sessionStore.currentUser != nil)

        let lastRegisterRequest = await authService.lastRegisterRequest
        #expect(lastRegisterRequest == RegisterRequest(username: "new-user", password: "pass", nickname: "新用户"))

        let lastLoginRequest = await authService.lastLoginRequest
        #expect(lastLoginRequest == LoginRequest(username: "new-user", password: "pass"))
    }

    @Test @MainActor func registerFailureSetsErrorAndDoesNotLogin() async {
        let authService = RecordingAuthService(registerError: URLError(.cannotConnectToHost))
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        let store = RegisterStore(
            authService: authService,
            sessionStore: sessionStore
        )
        store.username = "user"
        store.password = "pass"

        await store.register()

        #expect(store.error != nil)
        #expect(sessionStore.currentUser == nil)
        let lastLoginRequest = await authService.lastLoginRequest
        #expect(lastLoginRequest == nil)
    }

    @Test @MainActor func loginAfterRegisterFailureUsesDedicatedFallback() async {
        let authService = RecordingAuthService(loginError: SampleError())
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        let store = RegisterStore(
            authService: authService,
            sessionStore: sessionStore
        )
        store.username = "user"
        store.password = "pass"

        await store.register()

        #expect(store.error == .unknown("注册成功，但自动登录失败"))
        #expect(sessionStore.currentUser == nil)
    }

    @Test @MainActor func clearErrorRemovesCurrentError() async {
        let store = makeRegisterStore()
        store.username = ""
        store.password = ""

        await store.register()
        #expect(store.error != nil)

        store.clearError()
        #expect(store.error == nil)
    }

    @MainActor
    private func makeRegisterStore() -> RegisterStore {
        let sessionStore = AppSessionStore(
            tokenStore: InMemoryTokenStore(),
            userService: StubUserService()
        )
        return RegisterStore(
            authService: RecordingAuthService(),
            sessionStore: sessionStore
        )
    }
}

private actor RecordingAuthService: AuthService {
    private(set) var lastRegisterRequest: RegisterRequest?
    private(set) var lastLoginRequest: LoginRequest?
    let registerError: (any Error)?
    let loginError: (any Error)?

    init(registerError: (any Error)? = nil, loginError: (any Error)? = nil) {
        self.registerError = registerError
        self.loginError = loginError
    }

    func register(_ request: RegisterRequest) async throws -> CurrentUser {
        if let registerError {
            throw registerError
        }

        lastRegisterRequest = request
        return CurrentUser(username: request.username, nickname: request.nickname ?? request.username)
    }

    func login(_ request: LoginRequest) async throws -> TokenResponse {
        if let loginError {
            throw loginError
        }

        lastLoginRequest = request
        return TokenResponse(token: "test-token", tokenType: "bearer")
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

private struct SampleError: Error {}
