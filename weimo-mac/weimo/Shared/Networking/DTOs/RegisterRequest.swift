import Foundation

nonisolated struct RegisterRequest: Encodable, Equatable, Sendable {
    let username: String
    let password: String
    let nickname: String?

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(username.trimmingCharacters(in: .whitespacesAndNewlines), forKey: .username)
        try container.encode(password, forKey: .password)

        if let nickname {
            let trimmedNickname = nickname.trimmingCharacters(in: .whitespacesAndNewlines)
            if !trimmedNickname.isEmpty {
                try container.encode(trimmedNickname, forKey: .nickname)
            }
        }
    }

    private enum CodingKeys: String, CodingKey {
        case username
        case password
        case nickname
    }
}
