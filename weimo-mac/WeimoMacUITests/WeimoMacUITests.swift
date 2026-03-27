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

    private func memoCards(in app: XCUIApplication) -> XCUIElementQuery {
        app.descendants(matching: .any)
            .matching(NSPredicate(format: "identifier BEGINSWITH %@", "workspace.memoCard."))
    }

    private func anyElement(_ identifier: String, in app: XCUIApplication) -> XCUIElement {
        app.descendants(matching: .any)
            .matching(identifier: identifier)
            .firstMatch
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
        XCTAssertTrue(memoCards(in: app).firstMatch.waitForExistence(timeout: 2))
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

    func testNewMemoEditorSupportsRichMarkdownInput() throws {
        let app = launchAuthenticatedApp()

        XCTAssertTrue(app.buttons["workspace.newMemo"].waitForExistence(timeout: 2))
        app.buttons["workspace.newMemo"].tap()

        let editor = app.textViews["editor.text"]
        XCTAssertTrue(editor.waitForExistence(timeout: 2))
        editor.tap()
        editor.typeText("# 标题\n- [ ] 待办")

        let saveButton = app.buttons["editor.save"]
        XCTAssertTrue(saveButton.isEnabled)
        saveButton.tap()

        XCTAssertFalse(editor.waitForExistence(timeout: 1))
    }

    func testSettingsLinkOpensSettingsWindow() throws {
        let app = launchAuthenticatedApp()

        XCTAssertTrue(app.buttons["workspace.settings"].waitForExistence(timeout: 2))
        app.buttons["workspace.settings"].tap()

        XCTAssertTrue(app.textFields["settings.serverURL"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.otherElements["settings.appearance"].exists)
    }

    func testSelectingParentTagRowAppliesFilter() throws {
        let app = launchAuthenticatedApp()
        let planningRow = anyElement("workspace.tagTree.row.工作/规划", in: app)

        XCTAssertTrue(planningRow.waitForExistence(timeout: 2))
        planningRow.tap()

        XCTAssertTrue(anyElement("workspace.activeFilter.tag", in: app).waitForExistence(timeout: 2))
        XCTAssertEqual(memoCards(in: app).count, 3)
    }

    func testTappingDisclosureOnlyCollapsesTree() throws {
        let app = launchAuthenticatedApp()
        let disclosure = anyElement("workspace.tagTree.disclosure.项目", in: app)
        let nestedRow = anyElement("workspace.tagTree.row.项目/weimo", in: app)

        XCTAssertTrue(disclosure.waitForExistence(timeout: 2))
        XCTAssertTrue(nestedRow.exists)

        disclosure.tap()

        XCTAssertFalse(anyElement("workspace.activeFilter.tag", in: app).exists)
        XCTAssertFalse(nestedRow.exists)
    }

    func testSelectingMemoTagRevealsAndHighlightsTreeRow() throws {
        let app = launchAuthenticatedApp()
        let memoTag = app.buttons["workspace.memoTag.项目/weimo/mac"]
        let treeRow = anyElement("workspace.tagTree.row.项目/weimo/mac", in: app)

        XCTAssertTrue(memoTag.waitForExistence(timeout: 2))
        memoTag.tap()

        XCTAssertTrue(anyElement("workspace.activeFilter.tag", in: app).waitForExistence(timeout: 2))
        XCTAssertTrue(treeRow.waitForExistence(timeout: 2))
        XCTAssertEqual(treeRow.value as? String, "selected")
    }

    func testMemoCardMenuShowsEditAndDeleteActions() throws {
        let app = launchAuthenticatedApp()
        let menuButton = anyElement("workspace.memoCard.menu.8", in: app)

        XCTAssertTrue(menuButton.waitForExistence(timeout: 2))
        menuButton.tap()

        XCTAssertTrue(app.menuItems["编辑"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.menuItems["删除"].exists)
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
