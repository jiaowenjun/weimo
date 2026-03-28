//
//  MemoUTCArrayToDate.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

func memoUTCArrayToDate(_ input: [Int]) -> Date? {
    guard input.count == 9 else {
        return nil
    }

    let year = input[0]
    let ordinalDay = input[1]
    let hour = input[2]
    let minute = input[3]
    let second = input[4]
    let nanosecond = input[5]
    let offsetHour = input[6]
    let offsetMinute = input[7]
    let offsetSecond = input[8]

    guard let monthDay = memoOrdinalToMonthDay(year: year, ordinalDay: ordinalDay) else {
        return nil
    }

    var calendar = Calendar(identifier: .gregorian)
    if let utcTimeZone = TimeZone(secondsFromGMT: 0) {
        calendar.timeZone = utcTimeZone
    }

    let components = DateComponents(
        calendar: calendar,
        timeZone: calendar.timeZone,
        year: year,
        month: monthDay.month,
        day: monthDay.day,
        hour: hour,
        minute: minute,
        second: second,
        nanosecond: nanosecond
    )

    guard let date = calendar.date(from: components) else {
        return nil
    }

    let offsetSeconds = offsetHour * 3_600 + offsetMinute * 60 + offsetSecond
    return date.addingTimeInterval(TimeInterval(-offsetSeconds))
}

private func memoOrdinalToMonthDay(year: Int, ordinalDay: Int) -> (month: Int, day: Int)? {
    guard ordinalDay > 0 else {
        return nil
    }

    let monthDays = [
        31,
        memoIsLeapYear(year) ? 29 : 28,
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ]

    var remainingDays = ordinalDay
    for (index, daysInMonth) in monthDays.enumerated() {
        if remainingDays <= daysInMonth {
            return (index + 1, remainingDays)
        }

        remainingDays -= daysInMonth
    }

    return nil
}

private func memoIsLeapYear(_ year: Int) -> Bool {
    if year.isMultiple(of: 400) {
        return true
    }

    if year.isMultiple(of: 100) {
        return false
    }

    return year.isMultiple(of: 4)
}
