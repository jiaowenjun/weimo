import Foundation

nonisolated struct ReadingMemo: Identifiable, Equatable, Sendable {
    let id: Int
    let content: String
    let tags: [String]
    let updatedAt: Date
}

extension ReadingMemo {
    init(dto: MemoDTO) {
        self.id = dto.id
        self.content = dto.content
        self.tags = dto.tags
        self.updatedAt = Self.parseUTCArray(dto.mtUTC) ?? Self.parseUTCArray(dto.ctUTC) ?? Date()
    }

    /// Parses backend `time` crate JSON array:
    /// `[year, ordinal_day, hour, minute, second, nanosecond, offset_h, offset_m, offset_s]`
    private static func parseUTCArray(_ arr: [Int]) -> Date? {
        // 至少 year, ordinal, hour, minute, second（与后端 9 元组一致时可含 nanosecond + offset 分量）
        guard arr.count >= 5 else { return nil }
        let year = arr[0]
        let ordinal = arr[1]
        let hour = arr[2]
        let minute = arr[3]
        let second = min(max(arr[4], 0), 59)
        let offsetHours = arr.count > 6 ? arr[6] : 0
        let offsetMinutes = arr.count > 7 ? arr[7] : 0
        let offsetSecs = arr.count > 8 ? arr[8] : 0

        let cal = Calendar(identifier: .gregorian)
        guard (1 ... 366).contains(ordinal) else { return nil }
        guard let jan1 = cal.date(from: DateComponents(calendar: cal, year: year, month: 1, day: 1)) else { return nil }
        guard let civilDate = cal.date(byAdding: .day, value: ordinal - 1, to: jan1) else { return nil }
        let month = cal.component(.month, from: civilDate)
        let day = cal.component(.day, from: civilDate)

        let gmtOffset = offsetHours * 3600 + offsetMinutes * 60 + offsetSecs
        guard let tz = TimeZone(secondsFromGMT: gmtOffset) else { return nil }

        var comps = DateComponents(calendar: cal, timeZone: tz)
        comps.year = year
        comps.month = month
        comps.day = day
        comps.hour = hour
        comps.minute = minute
        comps.second = second
        return cal.date(from: comps)
    }
}
