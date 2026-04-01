import Foundation
import Testing
@testable import weimo

struct AppConfigurationTests {
    @Test func tokenStoreNamespaceUsesUITestEnvironmentValue() {
        let configuration = AppConfiguration(
            environment: [AppConfiguration.tokenStoreNamespaceEnvironmentKey: "weimo.ui-tests.123"],
            infoDictionary: [:],
            launchArguments: [],
            apiBaseURL: URL(string: "http://127.0.0.1:8000")!,
            usesMockAuthentication: false
        )

        #expect(configuration.tokenStoreNamespace == "weimo.ui-tests.123")
        #expect(configuration.tokenStoreService == "com.jwj.weimo.weimo.ui-tests.123")
        #expect(configuration.tokenStoreAccount == "accessToken")
    }

    @Test func blankTokenStoreNamespaceFallsBackToDefaultKeychainService() {
        let configuration = AppConfiguration(
            environment: [AppConfiguration.tokenStoreNamespaceEnvironmentKey: "   "],
            infoDictionary: [:],
            launchArguments: [],
            apiBaseURL: URL(string: "http://127.0.0.1:8000")!,
            usesMockAuthentication: false
        )

        #expect(configuration.tokenStoreNamespace == nil)
        #expect(configuration.tokenStoreService == "com.jwj.weimo")
    }
}
