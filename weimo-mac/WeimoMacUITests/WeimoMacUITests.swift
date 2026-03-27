import XCTest

@MainActor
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

    private func waitForNonExistence(_ element: XCUIElement, timeout: TimeInterval) -> Bool {
        let predicate = NSPredicate(format: "exists == false")
        let expectation = XCTNSPredicateExpectation(predicate: predicate, object: element)
        return XCTWaiter().wait(for: [expectation], timeout: timeout) == .completed
    }

    private func todayISODateString() -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.string(from: Date())
    }

    private func toggleTagDisclosure(_ tag: String, in app: XCUIApplication) {
        let disclosure = anyElement("workspace.tagTree.disclosure.\(tag)", in: app)
        XCTAssertTrue(disclosure.waitForExistence(timeout: 2))
        disclosure.tap()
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
        XCTAssertTrue(app.staticTexts["所有手记"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.textFields["workspace.search"].exists)
        XCTAssertTrue(memoCards(in: app).firstMatch.waitForExistence(timeout: 2))
    }

    func testWorkspaceToolbarKeepsCoreControlsHittable() throws {
        let app = launchAuthenticatedApp()

        XCTAssertTrue(app.staticTexts["workspace.toolbar.title"].waitForExistence(timeout: 2))

        let newMemoButton = app.buttons["workspace.newMemo"]
        let searchField = app.textFields["workspace.search"]
        let dateFilterButton = app.buttons["workspace.dateFilter"]

        XCTAssertTrue(newMemoButton.waitForExistence(timeout: 2))
        XCTAssertTrue(searchField.waitForExistence(timeout: 2))
        XCTAssertTrue(dateFilterButton.waitForExistence(timeout: 2))

        XCTAssertTrue(newMemoButton.isHittable)
        XCTAssertTrue(searchField.isHittable)
        XCTAssertTrue(dateFilterButton.isHittable)
    }

    func testWorkspaceToolbarControlsShareAlignedFrames() throws {
        let app = launchAuthenticatedApp()
        let newMemoButton = app.buttons["workspace.newMemo"]
        let searchField = app.textFields["workspace.search"]
        let dateFilterButton = app.buttons["workspace.dateFilter"]

        XCTAssertTrue(newMemoButton.waitForExistence(timeout: 2))
        XCTAssertTrue(searchField.waitForExistence(timeout: 2))
        XCTAssertTrue(dateFilterButton.waitForExistence(timeout: 2))

        let newMemoFrame = newMemoButton.frame
        let searchFrame = searchField.frame
        let dateFilterFrame = dateFilterButton.frame

        XCTAssertEqual(Double(newMemoFrame.height), Double(searchFrame.height), accuracy: 2)
        XCTAssertEqual(Double(searchFrame.height), Double(dateFilterFrame.height), accuracy: 2)

        XCTAssertEqual(Double(newMemoFrame.midY), Double(searchFrame.midY), accuracy: 2)
        XCTAssertEqual(Double(searchFrame.midY), Double(dateFilterFrame.midY), accuracy: 2)
    }

    func testLogoutButtonReturnsToLogin() throws {
        let app = launchAuthenticatedApp()

        let logoutButton = app.buttons["workspace.logout"]
        XCTAssertTrue(logoutButton.waitForExistence(timeout: 2))
        XCTAssertTrue(logoutButton.isHittable)

        logoutButton.tap()

        XCTAssertTrue(app.textFields["login.username"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.secureTextFields["login.password"].exists)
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

    func testMemoCardShowsTailContentForLongMemo() throws {
        let app = launchAuthenticatedApp()
        let headMarker = "WEIMO_FULL_PREVIEW_HEAD"
        let tailMarker = "WEIMO_FULL_PREVIEW_TAIL"
        let markdown = """
        # \(headMarker)

        First paragraph with enough text to ensure the old summary mode would cut it off before the tail marker appears in the card.

        Second paragraph keeps adding more content and increases card height naturally in the feed.

        - list item alpha
        - list item beta
        - list item gamma

        > quoted content for full preview verification

        \(tailMarker)
        """

        XCTAssertTrue(app.buttons["workspace.newMemo"].waitForExistence(timeout: 2))
        app.buttons["workspace.newMemo"].tap()

        let editor = app.textViews["editor.text"]
        XCTAssertTrue(editor.waitForExistence(timeout: 2))
        editor.tap()
        editor.typeText(markdown)

        let saveButton = app.buttons["editor.save"]
        XCTAssertTrue(saveButton.isEnabled)
        saveButton.tap()

        XCTAssertFalse(editor.waitForExistence(timeout: 1))
        XCTAssertTrue(app.staticTexts[headMarker].waitForExistence(timeout: 2))

        let memoFeed = anyElement("workspace.memoFeed", in: app)
        XCTAssertTrue(memoFeed.waitForExistence(timeout: 2))

        let tailElement = app.staticTexts[tailMarker]
        var tailVisible = tailElement.waitForExistence(timeout: 1)
        var attempts = 0

        while !tailVisible && attempts < 8 {
            memoFeed.swipeUp()
            tailVisible = tailElement.waitForExistence(timeout: 1)
            attempts += 1
        }

        XCTAssertTrue(tailVisible)
    }

    func testSettingsLinkOpensSettingsWindow() throws {
        let app = launchAuthenticatedApp()

        let settingsButton = app.buttons["workspace.settings"]
        XCTAssertTrue(settingsButton.waitForExistence(timeout: 2))
        XCTAssertTrue(settingsButton.isHittable)
        settingsButton.tap()

        XCTAssertTrue(app.textFields["settings.serverURL"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.otherElements["settings.appearance"].exists)
    }

    func testSelectingParentTagRowAppliesFilter() throws {
        let app = launchAuthenticatedApp()
        let planningRow = anyElement("workspace.tagTree.row.工作/规划", in: app)

        toggleTagDisclosure("工作", in: app)
        XCTAssertTrue(planningRow.waitForExistence(timeout: 2))
        planningRow.tap()

        XCTAssertTrue(anyElement("workspace.activeFilter.tag", in: app).waitForExistence(timeout: 2))
        XCTAssertEqual(memoCards(in: app).count, 3)
    }

    func testTagTreeStartsCollapsed() throws {
        let app = launchAuthenticatedApp()
        let projectDisclosure = anyElement("workspace.tagTree.disclosure.项目", in: app)
        let nestedRow = anyElement("workspace.tagTree.row.项目/weimo", in: app)

        XCTAssertTrue(projectDisclosure.waitForExistence(timeout: 2))
        XCTAssertFalse(nestedRow.exists)
    }

    func testQuickActionAllNotesClearsActiveTagFilter() throws {
        let app = launchAuthenticatedApp()
        let planningRow = anyElement("workspace.tagTree.row.工作/规划", in: app)
        let activeTagFilter = anyElement("workspace.activeFilter.tag", in: app)
        let allNotesButton = app.buttons["workspace.quickAction.allNotes"]

        toggleTagDisclosure("工作", in: app)
        XCTAssertTrue(planningRow.waitForExistence(timeout: 2))
        planningRow.tap()

        XCTAssertTrue(activeTagFilter.waitForExistence(timeout: 2))
        XCTAssertTrue(allNotesButton.waitForExistence(timeout: 2))

        allNotesButton.tap()

        XCTAssertTrue(waitForNonExistence(activeTagFilter, timeout: 2))
    }

    func testQuickActionTodayAppliesDateFilter() throws {
        let app = launchAuthenticatedApp()
        let todayButton = app.buttons["workspace.quickAction.today"]
        let activeDateFilter = anyElement("workspace.activeFilter.date", in: app)

        XCTAssertTrue(todayButton.waitForExistence(timeout: 2))
        XCTAssertFalse(activeDateFilter.exists)

        todayButton.tap()

        XCTAssertTrue(activeDateFilter.waitForExistence(timeout: 2))
    }

    func testSidebarQuickActionsAndTagsUseSeparatePanels() throws {
        let app = launchAuthenticatedApp()
        let quickActionsSection = anyElement("workspace.sidebar.quickActionsSection", in: app)
        let tagsSection = anyElement("workspace.sidebar.tagsSection", in: app)

        XCTAssertTrue(quickActionsSection.waitForExistence(timeout: 2))
        XCTAssertTrue(tagsSection.waitForExistence(timeout: 2))

        XCTAssertFalse(quickActionsSection.staticTexts["手记"].exists)
        XCTAssertTrue(tagsSection.staticTexts["标签"].waitForExistence(timeout: 2))
        XCTAssertTrue(app.buttons["workspace.quickAction.allNotes"].exists)
        XCTAssertTrue(app.buttons["workspace.quickAction.today"].exists)
    }

    func testSidebarFlowMatchesWebOrder() throws {
        let app = launchAuthenticatedApp()
        let statsSection = anyElement("workspace.sidebar.statsSection", in: app)
        let quickActionsSection = anyElement("workspace.sidebar.quickActionsSection", in: app)
        let tagsSection = anyElement("workspace.sidebar.tagsSection", in: app)

        XCTAssertTrue(statsSection.waitForExistence(timeout: 2))
        XCTAssertTrue(quickActionsSection.waitForExistence(timeout: 2))
        XCTAssertTrue(tagsSection.waitForExistence(timeout: 2))

        XCTAssertLessThan(statsSection.frame.minY, quickActionsSection.frame.minY)
        XCTAssertLessThan(quickActionsSection.frame.minY, tagsSection.frame.minY)
    }

    func testSidebarStatsPanelUsesSimplifiedCopyAndHeatmapFiltering() throws {
        let app = launchAuthenticatedApp()
        let statsSection = anyElement("workspace.sidebar.statsSection", in: app)
        let activeDateFilter = anyElement("workspace.activeFilter.date", in: app)
        let todayHeatmapCell = app.buttons["workspace.heatmap.day.\(todayISODateString())"]

        XCTAssertTrue(statsSection.waitForExistence(timeout: 2))
        XCTAssertFalse(statsSection.staticTexts["手记概览"].exists)
        XCTAssertFalse(statsSection.staticTexts["活动"].exists)
        XCTAssertTrue(statsSection.staticTexts["笔记"].waitForExistence(timeout: 2))
        XCTAssertTrue(statsSection.staticTexts["标签"].exists)
        XCTAssertTrue(statsSection.staticTexts["天"].exists)

        XCTAssertTrue(todayHeatmapCell.waitForExistence(timeout: 2))
        todayHeatmapCell.tap()

        XCTAssertTrue(activeDateFilter.waitForExistence(timeout: 2))
    }

    func testWorkspaceEmptyStatesUseConciseCopy() throws {
        let emptyApp = launchAuthenticatedApp(additionalArguments: ["--ui-memo-count=0"])

        XCTAssertTrue(emptyApp.staticTexts["暂无笔记"].waitForExistence(timeout: 2))
        XCTAssertTrue(emptyApp.staticTexts["写一条，或换个上下文。"].exists)

        emptyApp.terminate()

        let filteredApp = launchAuthenticatedApp()
        let searchField = filteredApp.textFields["workspace.search"]

        XCTAssertTrue(searchField.waitForExistence(timeout: 2))
        searchField.tap()
        searchField.typeText("不会命中的搜索条件")

        XCTAssertTrue(filteredApp.staticTexts["没有筛选结果"].waitForExistence(timeout: 2))
        XCTAssertTrue(filteredApp.staticTexts["换个条件试试。"].exists)
    }

    func testTappingDisclosureOnlyTogglesTreeWithoutSelecting() throws {
        let app = launchAuthenticatedApp()
        let disclosure = anyElement("workspace.tagTree.disclosure.项目", in: app)
        let nestedRow = anyElement("workspace.tagTree.row.项目/weimo", in: app)
        let activeTagFilter = anyElement("workspace.activeFilter.tag", in: app)

        XCTAssertTrue(disclosure.waitForExistence(timeout: 2))
        XCTAssertFalse(nestedRow.exists)

        disclosure.tap()

        XCTAssertFalse(activeTagFilter.exists)
        XCTAssertTrue(nestedRow.waitForExistence(timeout: 2))

        disclosure.tap()

        XCTAssertFalse(activeTagFilter.exists)
        XCTAssertTrue(waitForNonExistence(nestedRow, timeout: 2))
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

        let memoFeed = anyElement("workspace.memoFeed", in: app)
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
