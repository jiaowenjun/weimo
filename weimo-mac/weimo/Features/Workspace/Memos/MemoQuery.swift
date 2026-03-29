import Foundation

struct MemoQuery: Equatable, Sendable {
    var selectedTag: String = ""
    var searchText: String = ""
    var cursor: String?
    var pageSize: Int = 8
}
