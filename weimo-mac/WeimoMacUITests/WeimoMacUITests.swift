import XCTest

@MainActor
final class WeimoMacUITests: XCTestCase {
    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    func testLaunchShowsWorkspaceShell() throws {
        let app = XCUIApplication()
        app.launch()

        XCTAssertTrue(app.staticTexts["workspace.sidebar.user"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.staticTexts["workspace.hero.title"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.textFields["workspace.search"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.buttons["workspace.compose"].waitForExistence(timeout: 2))
        XCTAssertFalse(app.staticTexts["macOS 26 Shell"].exists)
        XCTAssertFalse(app.staticTexts["Native front-end shell"].exists)
        XCTAssertFalse(app.staticTexts["A native macOS 26 workspace shell built with SwiftUI and Liquid Glass."].exists)
    }

    func testToolbarControlsAreHittable() throws {
        let app = XCUIApplication()
        app.launch()

        let searchField = app.textFields["workspace.search"]
        let composeButton = app.buttons["workspace.compose"]

        XCTAssertTrue(searchField.waitForExistence(timeout: 2))
        XCTAssertTrue(composeButton.waitForExistence(timeout: 2))
        XCTAssertTrue(searchField.isHittable)
        XCTAssertTrue(composeButton.isHittable)
    }
}
