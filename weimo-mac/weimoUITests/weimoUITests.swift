//
//  weimoUITests.swift
//  weimoUITests
//
//  Created by 文均 on 2026/3/28.
//

import XCTest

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
    func testExample() throws {
        let app = XCUIApplication()
        app.launch()

        XCTAssertTrue(app.buttons["登录"].waitForExistence(timeout: 5))
        app.buttons["登录"].tap()

        XCTAssertTrue(app.staticTexts["张三"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["标签"].exists)
        XCTAssertTrue(app.staticTexts["写作"].exists)
    }

    @MainActor
    func testLaunchPerformance() throws {
        // This measures how long it takes to launch your application.
        measure(metrics: [XCTApplicationLaunchMetric()]) {
            XCUIApplication().launch()
        }
    }
}
