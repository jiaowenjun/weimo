import Foundation

nonisolated struct MemoCreateRequestDTO: Encodable, Equatable, Sendable {
    let content: String
    let tags: [String]
}
