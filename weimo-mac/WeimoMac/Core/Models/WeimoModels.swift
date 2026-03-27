import Foundation

typealias MemoID = Int

struct AuthSession: Equatable {
    let accessToken: String
}

struct TokenResponse: Codable, Equatable {
    let token: String
    let tokenType: String

    enum CodingKeys: String, CodingKey {
        case token
        case tokenType = "token_type"
    }
}

struct UserView: Codable, Equatable, Identifiable {
    let username: String
    let nickname: String

    var id: String { username }
}

struct MemoDTO: Codable, Equatable, Identifiable {
    let id: MemoID
    let createdAtUTC: [Int]
    let updatedAtUTC: [Int]
    let tags: [String]
    let content: String

    enum CodingKeys: String, CodingKey {
        case id
        case createdAtUTC = "ct_utc"
        case updatedAtUTC = "mt_utc"
        case tags
        case content
    }

    var memo: Memo {
        Memo(
            id: id,
            createdAt: DateArrayParser.date(from: createdAtUTC) ?? .distantPast,
            updatedAt: DateArrayParser.date(from: updatedAtUTC) ?? .distantPast,
            tags: tags,
            content: content
        )
    }
}

struct Memo: Identifiable, Equatable {
    let id: MemoID
    let createdAt: Date
    let updatedAt: Date
    let tags: [String]
    let content: String

    var createdAtDisplay: String {
        Self.displayFormatter.string(from: createdAt)
    }

    var createdDayDisplay: String {
        Self.dayFormatter.string(from: createdAt)
    }

    var summary: String {
        let compact = content
            .split(whereSeparator: \.isNewline)
            .map { $0.trimmingCharacters(in: .whitespaces) }
            .first(where: { !$0.isEmpty }) ?? "空白笔记"

        return compact
    }

    private static let displayFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "zh_CN")
        formatter.dateStyle = .long
        formatter.timeStyle = .short
        return formatter
    }()

    private static let dayFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "zh_CN")
        formatter.dateFormat = "yyyy 年 M 月 d 日 EEEE"
        return formatter
    }()
}

struct MemoPayload: Codable, Equatable {
    let content: String
    let tags: [String]
}

struct MemoUpdatePayload: Codable, Equatable {
    let content: String?
    let tags: [String]?
}

struct MemoTextFilter: Codable, Equatable {
    let contains: String
}

struct MemoSearchQuery: Codable, Equatable {
    var tag: String?
    var createdAt: MemoDateFilter?
    var text: MemoTextFilter?

    enum CodingKeys: String, CodingKey {
        case tag
        case createdAt = "created_at"
        case text
    }
}

struct MemoSearchRequestPayload: Codable, Equatable {
    var tag: String?
    var createdAt: MemoDateFilter?
    var text: MemoTextFilter?
    var cursor: String?
    var pageSize: Int?

    enum CodingKeys: String, CodingKey {
        case tag
        case createdAt = "created_at"
        case text
        case cursor
        case pageSize = "page_size"
    }
}

struct MemoSearchPageResponse: Codable, Equatable {
    let items: [MemoDTO]
    let nextCursor: String?
    let hasMore: Bool
    let totalCount: Int

    enum CodingKeys: String, CodingKey {
        case items
        case nextCursor = "next_cursor"
        case hasMore = "has_more"
        case totalCount = "total_count"
    }

    var page: MemoSearchPage {
        MemoSearchPage(
            items: items.map(\.memo),
            nextCursor: nextCursor,
            hasMore: hasMore,
            totalCount: totalCount
        )
    }
}

struct MemoSearchPage: Equatable {
    let items: [Memo]
    let nextCursor: String?
    let hasMore: Bool
    let totalCount: Int
}

struct TagTree: Codable, Equatable, Identifiable {
    let label: String
    let tag: String
    let itemCount: Int
    let children: [TagTree]

    enum CodingKeys: String, CodingKey {
        case label
        case tag
        case itemCount = "item_count"
        case children
    }

    var id: String {
        tag.isEmpty ? "root" : tag
    }
}

struct DailyNoteCountEntry: Codable, Equatable, Hashable {
    let dateValue: Int
    let count: Int

    init(dateValue: Int, count: Int) {
        self.dateValue = dateValue
        self.count = count
    }

    init(from decoder: any Decoder) throws {
        var container = try decoder.unkeyedContainer()
        self.dateValue = try container.decode(Int.self)
        self.count = try container.decode(Int.self)
    }

    func encode(to encoder: any Encoder) throws {
        var container = encoder.unkeyedContainer()
        try container.encode(dateValue)
        try container.encode(count)
    }

    var date: Date? {
        let year = dateValue / 10000
        let month = (dateValue / 100) % 100
        let day = dateValue % 100
        return Calendar.current.date(
            from: DateComponents(year: year, month: month, day: day)
        )
    }

    var dateString: String {
        guard let date else { return "" }
        return Self.isoFormatter.string(from: date)
    }

    private static let isoFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter
    }()
}

struct Stats: Codable, Equatable {
    let noteCount: Int
    let tagCount: Int
    let wordCount: Int
    let dailyNoteCount: [DailyNoteCountEntry]

    enum CodingKeys: String, CodingKey {
        case noteCount = "note_count"
        case tagCount = "tag_count"
        case wordCount = "word_count"
        case dailyNoteCount = "daily_note_count"
    }

    var dayCount: Int { dailyNoteCount.count }
}

enum DateArrayParser {
    static func date(from input: [Int]) -> Date? {
        guard input.count >= 6 else { return nil }

        let year = input[0]
        let ordinalDay = input[1]
        let hour = input[2]
        let minute = input[3]
        let second = input[4]
        let nanosecond = input[5]
        let offsetHour = input.count > 6 ? input[6] : 0
        let offsetMinute = input.count > 7 ? input[7] : 0
        let offsetSecond = input.count > 8 ? input[8] : 0

        guard
            let dayDate = Calendar(identifier: .gregorian).date(
                from: DateComponents(year: year, month: 1, day: 1)
            )?.addingTimeInterval(TimeInterval(max(ordinalDay - 1, 0) * 24 * 60 * 60))
        else {
            return nil
        }

        var utcCalendar = Calendar(identifier: .gregorian)
        utcCalendar.timeZone = TimeZone(secondsFromGMT: 0) ?? .gmt

        let components = utcCalendar.dateComponents([.year, .month, .day], from: dayDate)
        guard
            let utcDate = utcCalendar.date(
                from: DateComponents(
                    year: components.year,
                    month: components.month,
                    day: components.day,
                    hour: hour,
                    minute: minute,
                    second: second,
                    nanosecond: nanosecond
                )
            )
        else {
            return nil
        }

        let offset = TimeInterval(offsetHour * 3600 + offsetMinute * 60 + offsetSecond)
        return utcDate.addingTimeInterval(-offset)
    }
}
