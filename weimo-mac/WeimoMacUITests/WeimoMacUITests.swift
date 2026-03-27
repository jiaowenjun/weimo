import XCTest

final class WeimoMacUITests: XCTestCase {
    override func setUpWithError() throws {
        continueAfterFailure = false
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
}
