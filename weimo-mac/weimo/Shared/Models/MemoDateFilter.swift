import Foundation

nonisolated enum MemoDateFilterMode: String, CaseIterable, Identifiable, Sendable {
    case day
    case month
    case year

    var id: String { rawValue }

    var title: String {
        switch self {
        case .day: "日"
        case .month: "月"
        case .year: "年"
        }
    }

    var placeholder: String {
        switch self {
        case .day: "YYYY-MM-DD"
        case .month: "YYYY-MM"
        case .year: "YYYY"
        }
    }
}

nonisolated struct MemoDateFilter: Equatable, Sendable {
    let kind: MemoDateFilterMode
    let year: Int
    let month: Int?
    let day: Int?

    static func day(year: Int, month: Int, day: Int) -> MemoDateFilter {
        MemoDateFilter(kind: .day, year: year, month: month, day: day)
    }

    static func month(year: Int, month: Int) -> MemoDateFilter {
        MemoDateFilter(kind: .month, year: year, month: month, day: nil)
    }

    static func year(_ year: Int) -> MemoDateFilter {
        MemoDateFilter(kind: .year, year: year, month: nil, day: nil)
    }

    var label: String {
        switch kind {
        case .day:
            return "日期 \(year)年\(month ?? 0)月\(day ?? 0)日"
        case .month:
            return "日期 \(year)年\(month ?? 0)月"
        case .year:
            return "日期 \(year)年"
        }
    }

    var dayInputValue: String? {
        guard kind == .day, let month, let day else {
            return nil
        }

        return String(format: "%04d-%02d-%02d", year, month, day)
    }

    func matches(date: Date, calendar: Calendar = Calendar(identifier: .gregorian)) -> Bool {
        let components = calendar.dateComponents([.year, .month, .day], from: date)
        guard components.year == year else {
            return false
        }

        switch kind {
        case .day:
            return components.month == month && components.day == day
        case .month:
            return components.month == month
        case .year:
            return true
        }
    }

    static func parse(mode: MemoDateFilterMode, input: String) -> MemoDateFilter? {
        let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            return nil
        }

        switch mode {
        case .day:
            guard
                let match = trimmed.wholeMatch(of: /(\d{4})-(\d{2})-(\d{2})/),
                let year = Int(match.output.1),
                let month = Int(match.output.2),
                let day = Int(match.output.3),
                isValidDay(year: year, month: month, day: day)
            else {
                return nil
            }

            return .day(year: year, month: month, day: day)
        case .month:
            guard
                let match = trimmed.wholeMatch(of: /(\d{4})-(\d{2})/),
                let year = Int(match.output.1),
                let month = Int(match.output.2),
                (1...12).contains(month)
            else {
                return nil
            }

            return .month(year: year, month: month)
        case .year:
            guard
                let match = trimmed.wholeMatch(of: /(\d{4})/),
                let year = Int(match.output.1)
            else {
                return nil
            }

            return .year(year)
        }
    }

    static func adaptInputValue(_ value: String, to mode: MemoDateFilterMode) -> String {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            return ""
        }

        switch mode {
        case .year:
            return trimmed.wholeMatch(of: /(\d{4}).*/).map { String($0.output.1) } ?? ""
        case .month:
            guard let match = trimmed.wholeMatch(of: /(\d{4})-(\d{2}).*/) else {
                return ""
            }
            return "\(match.output.1)-\(match.output.2)"
        case .day:
            return trimmed.wholeMatch(of: /\d{4}-\d{2}-\d{2}/) != nil ? trimmed : ""
        }
    }

    static func todayInputValue(date: Date = .now, calendar: Calendar = Calendar.current) -> String {
        let components = calendar.dateComponents([.year, .month, .day], from: date)
        return String(
            format: "%04d-%02d-%02d",
            components.year ?? 0,
            components.month ?? 0,
            components.day ?? 0
        )
    }

    static func currentMonthInputValue(
        date: Date = .now,
        calendar: Calendar = Calendar.current
    ) -> String {
        let components = calendar.dateComponents([.year, .month], from: date)
        return String(
            format: "%04d-%02d",
            components.year ?? 0,
            components.month ?? 0
        )
    }

    static func currentYearInputValue(date: Date = .now, calendar: Calendar = Calendar.current) -> String {
        let components = calendar.dateComponents([.year], from: date)
        return String(format: "%04d", components.year ?? 0)
    }

    private static func isValidDay(year: Int, month: Int, day: Int) -> Bool {
        guard (1...12).contains(month), (1...31).contains(day) else {
            return false
        }

        var components = DateComponents()
        components.calendar = Calendar(identifier: .gregorian)
        components.year = year
        components.month = month
        components.day = day
        return components.date != nil
    }
}

extension MemoDateFilter: Encodable {
    enum CodingKeys: String, CodingKey {
        case kind
        case year
        case month
        case day
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(kind.rawValue, forKey: .kind)
        try container.encode(year, forKey: .year)
        try container.encodeIfPresent(month, forKey: .month)
        try container.encodeIfPresent(day, forKey: .day)
    }
}
