import Foundation

nonisolated struct DailyNoteCountEntry: Equatable, Sendable {
    let dayKey: Int
    let count: Int

    var dateString: String {
        let value = String(dayKey)
        guard value.count == 8 else {
            return value
        }

        let year = value.prefix(4)
        let month = value.dropFirst(4).prefix(2)
        let day = value.suffix(2)
        return "\(year)-\(month)-\(day)"
    }

    var displayLabel: String {
        let value = String(dayKey)
        guard value.count == 8 else {
            return value
        }

        let year = value.prefix(4)
        let month = value.dropFirst(4).prefix(2)
        let day = value.suffix(2)
        return "\(year)年\(month)月\(day)日"
    }
}

extension DailyNoteCountEntry: Decodable {
    init(from decoder: Decoder) throws {
        var container = try decoder.unkeyedContainer()
        dayKey = try container.decode(Int.self)
        count = try container.decode(Int.self)
    }
}

nonisolated struct WorkspaceStats: Decodable, Equatable, Sendable {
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
}

extension WorkspaceStats {
    var sortedDailyNoteCount: [DailyNoteCountEntry] {
        dailyNoteCount.sorted { lhs, rhs in
            lhs.dayKey > rhs.dayKey
        }
    }

    var recentActiveDays: [DailyNoteCountEntry] {
        sortedDailyNoteCount
            .filter { $0.count > 0 }
            .prefix(6)
            .map { $0 }
    }
}
