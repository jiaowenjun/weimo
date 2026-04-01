import Foundation

nonisolated struct MemoDTO: Decodable, Equatable, Sendable {
    let id: Int
    let ctUTC: [Int]
    let mtUTC: [Int]
    let tags: [String]
    let content: String

    enum CodingKeys: String, CodingKey {
        case id
        case ctUTC = "ct_utc"
        case mtUTC = "mt_utc"
        case tags
        case content
    }
}
