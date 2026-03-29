import XCTest

private let uiTestMockAuthArgument = "-WeimoUITestMockAuth"
private let uiTestMockAuthEnvironmentKey = "WEIMO_UI_TEST_MOCK_AUTH"
private let uiTestTokenSuiteEnvironmentKey = "WEIMO_AUTH_USER_DEFAULTS_SUITE"
private let uiTestAPIBaseURLEnvironmentKey = "WEIMO_API_BASE_URL"
private let ignoreStateRestorationArguments = ["-ApplePersistenceIgnoreState", "YES"]

final class weimoUITests: XCTestCase {

    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    @MainActor
    func testMockAuthLaunchShowsMainWorkspace() throws {
        let app = makeApp(useMockAuth: true)
        app.launch()

        let displayName = app.descendants(matching: .any)["sidebarDisplayName"]
        XCTAssertTrue(displayName.waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["标签"].exists)
        XCTAssertTrue(app.buttons["新建"].exists)
    }

    @MainActor
    func testLaunchWithoutMockAuthShowsLoginPanel() throws {
        let app = makeApp()
        app.launch()

        XCTAssertTrue(app.staticTexts["登录到 weimo"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.textFields["loginUsernameField"].exists)
        XCTAssertTrue(app.secureTextFields["loginPasswordField"].exists)
    }

    @MainActor
    func testLoginValidationShowsAlert() throws {
        let app = makeApp()
        app.launch()

        let loginButton = app.buttons["loginSubmitButton"]
        XCTAssertTrue(loginButton.waitForExistence(timeout: 5))

        loginButton.click()

        XCTAssertTrue(app.staticTexts["无法登录"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["请填写用户名"].waitForExistence(timeout: 3))
    }

    @MainActor
    func testNetworkFailureShowsAlert() throws {
        let app = makeApp(apiBaseURL: "http://127.0.0.1:9")
        app.launch()

        let usernameField = app.textFields["loginUsernameField"]
        XCTAssertTrue(usernameField.waitForExistence(timeout: 5))
        usernameField.click()
        usernameField.typeText("1")

        let passwordField = app.secureTextFields["loginPasswordField"]
        XCTAssertTrue(passwordField.waitForExistence(timeout: 3))
        passwordField.click()
        passwordField.typeText("1")

        let loginButton = app.buttons["loginSubmitButton"]
        XCTAssertTrue(loginButton.waitForExistence(timeout: 2))
        loginButton.click()

        XCTAssertTrue(app.staticTexts["无法登录"].waitForExistence(timeout: 10))
        XCTAssertTrue(app.staticTexts["网络不可用，请检查连接"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testSearchChangesVisibleMemoList() throws {
        let app = makeApp(useMockAuth: true)
        app.launch()

        let displayName = app.descendants(matching: .any)["sidebarDisplayName"]
        XCTAssertTrue(displayName.waitForExistence(timeout: 5))

        sleep(1)

        let searchField = app.searchFields.firstMatch
        XCTAssertTrue(searchField.waitForExistence(timeout: 3))
        searchField.click()
        searchField.typeText("zzz_no_match_zzz")

        sleep(2)

        XCTAssertTrue(app.staticTexts["暂无笔记"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testLaunchPerformance() throws {
        measure(metrics: [XCTApplicationLaunchMetric()]) {
            let app = makeApp(useMockAuth: true)
            app.launch()
        }
    }

    private func makeApp(useMockAuth: Bool = false, apiBaseURL: String? = nil) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments += ignoreStateRestorationArguments
        app.launchEnvironment[uiTestTokenSuiteEnvironmentKey] = "weimo.ui-tests.\(UUID().uuidString)"

        if useMockAuth {
            app.launchArguments.append(uiTestMockAuthArgument)
            app.launchEnvironment[uiTestMockAuthEnvironmentKey] = "1"
        }

        if let apiBaseURL {
            app.launchEnvironment[uiTestAPIBaseURLEnvironmentKey] = apiBaseURL
        }

        return app
    }
}
