import Foundation

struct MemoDTO: Decodable, Equatable, Sendable {
    let id: Int
    let ctUTC: String
    let mtUTC: String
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
