import XCTest

final class WeimoMacUITests: XCTestCase {
    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    @discardableResult
    private func launchAuthenticatedApp(additionalArguments: [String] = []) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["--uitesting", "--ui-authenticated"] + additionalArguments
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

    func testMemoFeedAutomaticallyLoadsNextPageWhenScrollingNearBottom() throws {
        let app = launchAuthenticatedApp(additionalArguments: ["--ui-memo-count=25"])

        let memoFeed = app.scrollViews["workspace.memoFeed"]
        XCTAssertTrue(memoFeed.waitForExistence(timeout: 2))
        XCTAssertFalse(app.buttons["workspace.loadMoreMemos"].exists)

        let secondPageMemo = app.descendants(matching: .any)["workspace.memoCard.21"]
        XCTAssertFalse(secondPageMemo.exists)

        var didLoadNextPage = secondPageMemo.waitForExistence(timeout: 1)
        var attempts = 0

        while !didLoadNextPage && attempts < 6 {
            memoFeed.swipeUp()
            didLoadNextPage = secondPageMemo.waitForExistence(timeout: 1)
            attempts += 1
        }

        XCTAssertTrue(didLoadNextPage)
        XCTAssertFalse(app.buttons["workspace.loadMoreMemos"].exists)
    }
}
