import XCTest
@testable import WeimoMac

final class WorkspaceShellStateTests: XCTestCase {
    func testDefaultShellStateMatchesInitialUI() {
        let state = WorkspaceShellState()

        XCTAssertEqual(state.userName, "user")
        XCTAssertEqual(state.title, "weimo")
        XCTAssertEqual(state.selection, .weimo)
    }

    func testSidebarDestinationMetadataIsStable() {
        XCTAssertEqual(SidebarDestination.weimo.title, "Weimo")
        XCTAssertEqual(SidebarDestination.weimo.systemImage, "square.grid.2x2.fill")
    }
}
