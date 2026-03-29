import Foundation
import Observation

@MainActor
@Observable
final class LoginStore {
    var username = ""
    var password = ""
    private(set) var isSubmitting = false
    private(set) var error: AppError?

    @ObservationIgnored private let authService: any AuthService
    @ObservationIgnored private let sessionStore: AppSessionStore

    init(authService: any AuthService, sessionStore: AppSessionStore) {
        self.authService = authService
        self.sessionStore = sessionStore
    }

    func login() async {
        guard !isSubmitting else { return }
        error = nil

        let trimmedUsername = username.trimmingCharacters(in: .whitespacesAndNewlines)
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

        do {
            let response = try await authService.login(
                LoginRequest(username: trimmedUsername, password: password)
            )
            try await sessionStore.completeLogin(token: response.token)
        } catch {
            self.error = AppError(from: error, fallback: "登录失败")
        }
    }

    func clearError() {
        error = nil
    }
}
