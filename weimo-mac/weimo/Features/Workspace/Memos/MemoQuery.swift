import Foundation

nonisolated struct MemoQuery: Equatable, Sendable {
    static let defaultPageSize = 8

    var selectedTag: String = ""
    var searchText: String = ""
    var dateFilter: MemoDateFilter?
    var cursor: String?
    var pageSize: Int = Self.defaultPageSize

    var request: MemoSearchRequestDTO {
        MemoSearchRequestDTO(
            pageSize: pageSize,
            tag: normalizedSelectedTag,
            createdAt: dateFilter,
            cursor: normalizedCursor,
            text: normalizedSearchText.map(MemoTextFilter.init(contains:))
        )
    }

    var normalizedSelectedTag: String? {
        Self.normalizedTag(from: selectedTag)
    }

    var normalizedSearchText: String? {
        Self.normalizedSearchText(from: searchText)
    }

    var normalizedCursor: String? {
        Self.normalizedCursor(from: cursor)
    }

    var firstPage: MemoQuery {
        var query = self
        query.cursor = nil
        return query
    }

    func nextPage(cursor: String) -> MemoQuery {
        var query = self
        query.cursor = cursor
        return query
    }

    static func normalizedTag(from candidate: String) -> String? {
        normalizedString(from: candidate)
    }

    static func normalizedSearchText(from candidate: String) -> String? {
        normalizedString(from: candidate)
    }

    static func normalizedCursor(from candidate: String?) -> String? {
        normalizedString(from: candidate)
    }

    private static func normalizedString(from candidate: String?) -> String? {
        guard let candidate else {
            return nil
        }

        let trimmed = candidate.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }
}
