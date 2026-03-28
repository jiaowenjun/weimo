//
//  weimoUITests.swift
//  weimoUITests
//
//  Created by 文均 on 2026/3/28.
//

import XCTest

private let uiTestMockAuthArgument = "-WeimoUITestMockAuth"
private let uiTestMockAuthEnvironmentKey = "WEIMO_UI_TEST_MOCK_AUTH"
private let uiTestTokenSuiteEnvironmentKey = "WEIMO_AUTH_USER_DEFAULTS_SUITE"
private let uiTestAPIBaseURLEnvironmentKey = "WEIMO_API_BASE_URL"
private let ignoreStateRestorationArguments = ["-ApplePersistenceIgnoreState", "YES"]

final class weimoUITests: XCTestCase {

    override func setUpWithError() throws {
        // Put setup code here. This method is called before the invocation of each test method in the class.

        // In UI tests it is usually best to stop immediately when a failure occurs.
        continueAfterFailure = false

        // In UI tests it’s important to set the initial state - such as interface orientation - required for your tests before they run. The setUp method is a good place to do this.
    }

    override func tearDownWithError() throws {
        // Put teardown code here. This method is called after the invocation of each test method in the class.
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
        XCTAssertTrue(app.textFields["用户名"].exists)
        XCTAssertTrue(app.secureTextFields["密码"].exists)
    }

    @MainActor
    func testLoginValidationShowsAlert() throws {
        let app = makeApp()
        app.launch()

        let loginButton = app.buttons["登录"]
        XCTAssertTrue(loginButton.waitForExistence(timeout: 5))

        loginButton.click()

        XCTAssertTrue(app.staticTexts["无法登录"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["请填写用户名"].waitForExistence(timeout: 3))
    }

    @MainActor
    func testNetworkFailureShowsAlert() throws {
        let app = makeApp(apiBaseURL: "http://127.0.0.1:9")
        app.launch()

        let usernameField = app.textFields["用户名"]
        XCTAssertTrue(usernameField.waitForExistence(timeout: 5))
        usernameField.click()
        usernameField.typeText("1")

        let passwordField = app.secureTextFields["密码"]
        XCTAssertTrue(passwordField.waitForExistence(timeout: 2))
        passwordField.click()
        passwordField.typeText("1")

        let loginButton = app.buttons["登录"]
        XCTAssertTrue(loginButton.exists)
        loginButton.click()

        XCTAssertTrue(app.staticTexts["无法登录"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["网络不可用，请检查连接"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testLaunchPerformance() throws {
        // This measures how long it takes to launch your application.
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
