import Foundation

@MainActor
struct AppComposition {
    let tokenStore: any TokenStore
    let authService: any AuthService
    let userService: any UserService
    let tagService: any TagService
    let memoService: any MemoService

    static func live(configuration: AppConfiguration) -> AppComposition {
        let tokenStore = KeychainTokenStore(
            service: configuration.tokenStoreService,
            account: configuration.tokenStoreAccount
        )

        let sessionConfig = URLSessionConfiguration.default
        sessionConfig.httpCookieStorage = HTTPCookieStorage.shared
        sessionConfig.httpShouldSetCookies = true
        let session = URLSession(configuration: sessionConfig)

        let refreshCoordinator = TokenRefreshCoordinator(
            baseURL: configuration.apiBaseURL,
            session: session,
            tokenStore: tokenStore
        )

        let httpClient = AuthenticatedHTTPClient(
            session: session,
            tokenStore: tokenStore,
            refreshCoordinator: refreshCoordinator
        )

        return AppComposition(
            tokenStore: tokenStore,
            authService: LiveAuthService(baseURL: configuration.apiBaseURL, session: session),
            userService: LiveUserService(client: httpClient, baseURL: configuration.apiBaseURL),
            tagService: LiveTagService(client: httpClient, baseURL: configuration.apiBaseURL),
            memoService: LiveMemoService(client: httpClient, baseURL: configuration.apiBaseURL)
        )
    }

    static func mock(user: CurrentUser = CurrentUser(username: "weimo-ui-test", nickname: "测试用户")) -> AppComposition {
        AppComposition(
            tokenStore: InMemoryTokenStore(token: "mock-access-token"),
            authService: MockAuthService(),
            userService: MockUserService(user: user),
            tagService: MockTagService(),
            memoService: MockMemoService()
        )
    }
}
