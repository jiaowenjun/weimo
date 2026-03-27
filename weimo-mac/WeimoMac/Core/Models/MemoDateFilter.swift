import Foundation

enum MemoDateFilterMode: String, CaseIterable, Identifiable {
    case day
    case month
    case year

    var id: String { rawValue }

    var title: String {
        switch self {
        case .day:
            return "按日"
        case .month:
            return "按月"
        case .year:
            return "按年"
        }
    }
}

enum MemoDateFilter: Codable, Equatable {
    case day(year: Int, month: Int, day: Int)
    case month(year: Int, month: Int)
    case year(year: Int)

    enum CodingKeys: String, CodingKey {
        case kind
        case year
        case month
        case day
    }

    enum Kind: String, Codable {
        case day
        case month
        case year
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let kind = try container.decode(Kind.self, forKey: .kind)

        switch kind {
        case .day:
            self = .day(
                year: try container.decode(Int.self, forKey: .year),
                month: try container.decode(Int.self, forKey: .month),
                day: try container.decode(Int.self, forKey: .day)
            )
        case .month:
            self = .month(
                year: try container.decode(Int.self, forKey: .year),
                month: try container.decode(Int.self, forKey: .month)
            )
        case .year:
            self = .year(year: try container.decode(Int.self, forKey: .year))
        }
    }

    func encode(to encoder: any Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)

        switch self {
        case let .day(year, month, day):
            try container.encode(Kind.day, forKey: .kind)
            try container.encode(year, forKey: .year)
            try container.encode(month, forKey: .month)
            try container.encode(day, forKey: .day)
        case let .month(year, month):
            try container.encode(Kind.month, forKey: .kind)
            try container.encode(year, forKey: .year)
            try container.encode(month, forKey: .month)
        case let .year(year):
            try container.encode(Kind.year, forKey: .kind)
            try container.encode(year, forKey: .year)
        }
    }

    var label: String {
        switch self {
        case let .day(year, month, day):
            return "日期 \(year)年\(month)月\(day)日"
        case let .month(year, month):
            return "日期 \(year)年\(month)月"
        case let .year(year):
            return "日期 \(year)年"
        }
    }

    var exactDayString: String? {
        switch self {
        case let .day(year, month, day):
            return String(format: "%04d-%02d-%02d", year, month, day)
        default:
            return nil
        }
    }

    func matches(date: Date) -> Bool {
        let calendar = Calendar.current
        let components = calendar.dateComponents([.year, .month, .day], from: date)

        switch self {
        case let .day(year, month, day):
            return components.year == year &&
                components.month == month &&
                components.day == day
        case let .month(year, month):
            return components.year == year &&
                components.month == month
        case let .year(year):
            return components.year == year
        }
    }

    static func build(mode: MemoDateFilterMode, value: String) -> MemoDateFilter? {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }

        switch mode {
        case .day:
            let parts = trimmed.split(separator: "-")
            guard parts.count == 3,
                  let year = Int(parts[0]),
                  let month = Int(parts[1]),
                  let day = Int(parts[2]),
                  isValidDay(year: year, month: month, day: day) else {
                return nil
            }
            return .day(year: year, month: month, day: day)
        case .month:
            let parts = trimmed.split(separator: "-")
            guard parts.count == 2,
                  let year = Int(parts[0]),
                  let month = Int(parts[1]),
                  (1...12).contains(month) else {
                return nil
            }
            return .month(year: year, month: month)
        case .year:
            guard trimmed.count == 4, let year = Int(trimmed) else { return nil }
            return .year(year: year)
        }
    }

    static func adapt(value: String, to nextMode: MemoDateFilterMode) -> String {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return "" }

        switch nextMode {
        case .year:
            return String(trimmed.prefix(4))
        case .month:
            let parts = trimmed.split(separator: "-")
            guard parts.count >= 2 else { return "" }
            return "\(parts[0])-\(parts[1])"
        case .day:
            let parts = trimmed.split(separator: "-")
            guard parts.count == 3 else { return "" }
            return trimmed
        }
    }

    static func isValidDay(year: Int, month: Int, day: Int) -> Bool {
        guard (1...12).contains(month), (1...31).contains(day) else { return false }
        let calendar = Calendar(identifier: .gregorian)
        guard let date = calendar.date(
            from: DateComponents(year: year, month: month, day: day)
        ) else {
            return false
        }

        let resolved = calendar.dateComponents([.year, .month, .day], from: date)
        return resolved.year == year &&
            resolved.month == month &&
            resolved.day == day
    }
}
