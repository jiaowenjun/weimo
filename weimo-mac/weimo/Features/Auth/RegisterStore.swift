import Foundation
import Observation

@MainActor
@Observable
final class RegisterStore {
    var username = ""
    var nickname = ""
    var password = ""
    private(set) var isSubmitting = false
    private(set) var error: AppError?

    @ObservationIgnored private let authService: any AuthService
    @ObservationIgnored private let sessionStore: AppSessionStore

    init(authService: any AuthService, sessionStore: AppSessionStore) {
        self.authService = authService
        self.sessionStore = sessionStore
    }

    func register() async {
        guard !isSubmitting else { return }
        error = nil

        let trimmedUsername = username.trimmingCharacters(in: .whitespacesAndNewlines)
        let trimmedNickname = nickname.trimmingCharacters(in: .whitespacesAndNewlines)

        guard !trimmedUsername.isEmpty else {
            error = .validationFailed(message: "请填写用户名")
            return
        }

        guard !password.isEmpty else {
            error = .validationFailed(message: "请填写密码")
            return
        }

        isSubmitting = true
        defer { isSubmitting = false }

        let registerRequest = RegisterRequest(
            username: trimmedUsername,
            password: password,
            nickname: trimmedNickname.isEmpty ? nil : trimmedNickname
        )

        do {
            _ = try await authService.register(registerRequest)
        } catch {
            self.error = AppError(from: error, fallback: "注册失败")
            return
        }

        do {
            let tokenResponse = try await authService.login(
                LoginRequest(username: trimmedUsername, password: password)
            )
            try await sessionStore.completeLogin(token: tokenResponse.token)
        } catch {
            self.error = AppError(from: error, fallback: "注册成功，但自动登录失败")
        }
    }

    func clearError() {
        error = nil
    }
}
