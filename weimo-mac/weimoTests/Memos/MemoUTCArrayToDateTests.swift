//
//  MemoUTCArrayToDateTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Testing
@testable import weimo

struct MemoUTCArrayToDateTests {
    @Test func convertsOrdinalDateArrayIntoUTCDate() {
        let date = memoUTCArrayToDate([2026, 87, 9, 30, 45, 123_000_000, 0, 0, 0])

        #expect(memoDatesMatch(date, memoTestDate("2026-03-28T09:30:45.123Z")))
    }

    @Test func supportsLeapYearOrdinalDay() {
        let date = memoUTCArrayToDate([2024, 60, 0, 0, 0, 0, 0, 0, 0])

        #expect(memoDatesMatch(date, memoTestDate("2024-02-29T00:00:00.000Z")))
    }

    @Test func subtractsPositiveOffsetToRecoverUTCInstant() {
        let date = memoUTCArrayToDate([2024, 60, 8, 0, 0, 0, 8, 0, 0])

        #expect(memoDatesMatch(date, memoTestDate("2024-02-29T00:00:00.000Z")))
    }

    @Test func returnsNilForMalformedInput() {
        #expect(memoUTCArrayToDate([2024, 60, 8, 0, 0, 0, 8, 0]) == nil)
        #expect(memoUTCArrayToDate([2024, 400, 8, 0, 0, 0, 0, 0, 0]) == nil)
    }
}

private func memoTestDate(_ iso8601: String) -> Date? {
    let formatter = ISO8601DateFormatter()
    formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return formatter.date(from: iso8601)
}

private func memoDatesMatch(_ lhs: Date?, _ rhs: Date?, tolerance: TimeInterval = 0.000_5) -> Bool {
    guard let lhs, let rhs else {
        return lhs == nil && rhs == nil
    }

    return abs(lhs.timeIntervalSince1970 - rhs.timeIntervalSince1970) < tolerance
}
