import Foundation
import Observation

@MainActor
@Observable
final class AppSessionStore {
    private(set) var currentUser: CurrentUser?
    private(set) var isRestoringSession = false
    private(set) var didAttemptRestore: Bool

    @ObservationIgnored private let tokenStore: any TokenStore
    @ObservationIgnored private let userService: any UserService

    init(tokenStore: any TokenStore, userService: any UserService) {
        self.tokenStore = tokenStore
        self.userService = userService
        self.didAttemptRestore = false
    }

    init(currentUser: CurrentUser) {
        self.tokenStore = InMemoryTokenStore()
        self.userService = PresetUserService(user: currentUser)
        self.currentUser = currentUser
        self.didAttemptRestore = true
    }

    func completeLogin(token: String) async throws {
        tokenStore.save(token: token)
        do {
            let user = try await userService.fetchCurrentUser()
            currentUser = user
        } catch {
            tokenStore.clear()
            throw error
        }
    }

    func restoreSessionIfNeeded() async {
        guard !didAttemptRestore else { return }
        didAttemptRestore = true

        guard tokenStore.load() != nil else { return }

        isRestoringSession = true
        defer { isRestoringSession = false }

        do {
            let user = try await userService.fetchCurrentUser()
            currentUser = user
        } catch {
            tokenStore.clear()
        }
    }

    func logout() {
        currentUser = nil
        tokenStore.clear()
    }

    func handleAuthFailure() {
        currentUser = nil
        tokenStore.clear()
    }
}

private struct PresetUserService: UserService {
    let user: CurrentUser
    func fetchCurrentUser() async throws -> CurrentUser { user }
}
