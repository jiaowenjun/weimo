import XCTest

final class WeimoMacUITests: XCTestCase {
    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    @discardableResult
    private func launchAuthenticatedApp() -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["--uitesting", "--ui-authenticated"]
        app.launch()
        return app
    }

    func testLaunchShowsLoginByDefault() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--uitesting"]
        app.launch()

        XCTAssertTrue(app.textFields["login.username"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.secureTextFields["login.password"].exists)
    }

    func testAuthenticatedScenarioShowsWorkspace() throws {
        let app = XCUIApplication()
        app.launchArguments = ["--uitesting", "--ui-authenticated"]
        app.launch()

        XCTAssertTrue(app.buttons["workspace.newMemo"].waitForExistence(timeout: 2))
        let memoCards = app.descendants(matching: .any)
            .matching(NSPredicate(format: "identifier BEGINSWITH %@", "workspace.memoCard."))
        XCTAssertTrue(memoCards.firstMatch.waitForExistence(timeout: 2))
    }

    func testDateFilterPopoverCanOpen() throws {
        let app = launchAuthenticatedApp()

        XCTAssertTrue(app.buttons["workspace.dateFilter"].waitForExistence(timeout: 2))
        app.buttons["workspace.dateFilter"].tap()

        XCTAssertTrue(app.buttons["workspace.dateFilter.today"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.buttons["workspace.dateFilter.clear"].exists)
    }

    func testNewMemoShortcutOpensEditor() throws {
        let app = launchAuthenticatedApp()

        XCTAssertTrue(app.buttons["workspace.newMemo"].waitForExistence(timeout: 2))
        app.typeKey("n", modifierFlags: .command)

        XCTAssertTrue(app.buttons["editor.save"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.buttons["editor.cancel"].exists)
    }

    func testSettingsLinkOpensSettingsWindow() throws {
        let app = launchAuthenticatedApp()

        XCTAssertTrue(app.buttons["workspace.settings"].waitForExistence(timeout: 2))
        app.buttons["workspace.settings"].tap()

        XCTAssertTrue(app.textFields["settings.serverURL"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.otherElements["settings.appearance"].exists)
    }
}
