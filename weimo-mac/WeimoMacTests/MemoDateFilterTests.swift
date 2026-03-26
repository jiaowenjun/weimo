import XCTest
@testable import WeimoMac

final class MemoDateFilterTests: XCTestCase {
    func testBuildDayMonthYearFilters() {
        XCTAssertEqual(
            MemoDateFilter.build(mode: .day, value: "2026-03-26"),
            .day(year: 2026, month: 3, day: 26)
        )
        XCTAssertEqual(
            MemoDateFilter.build(mode: .month, value: "2026-03"),
            .month(year: 2026, month: 3)
        )
        XCTAssertEqual(
            MemoDateFilter.build(mode: .year, value: "2026"),
            .year(year: 2026)
        )
    }

    func testInvalidDatesReturnNil() {
        XCTAssertNil(MemoDateFilter.build(mode: .day, value: "2026-02-30"))
        XCTAssertNil(MemoDateFilter.build(mode: .month, value: "2026-99"))
        XCTAssertNil(MemoDateFilter.build(mode: .year, value: "26"))
    }

    func testAdaptInputAcrossModes() {
        XCTAssertEqual(MemoDateFilter.adapt(value: "2026-03-26", to: .month), "2026-03")
        XCTAssertEqual(MemoDateFilter.adapt(value: "2026-03-26", to: .year), "2026")
        XCTAssertEqual(MemoDateFilter.adapt(value: "2026-03", to: .day), "")
    }
}
