import Foundation

nonisolated struct MemoUpdateRequestDTO: Encodable, Equatable, Sendable {
    let content: String?
    let tags: [String]?
}
