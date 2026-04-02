import Foundation

nonisolated struct TagRenameRequestDTO: Encodable, Equatable, Sendable {
    let newTag: String

    enum CodingKeys: String, CodingKey {
        case newTag = "new_tag"
    }
}

protocol TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO
    func rename(oldTag: String, newTag: String) async throws
}

struct LiveTagService: TagService {
    let client: AuthenticatedHTTPClient
    let baseURL: URL

    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        var request = URLRequest(url: baseURL.appending(path: "tag/meta"))
        request.httpMethod = "GET"
        request.setValue("application/json", forHTTPHeaderField: "Accept")

        let (data, response) = try await client.send(request)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try JSONDecoder().decode(TagTreeMetaDTO.self, from: data)
    }

    func rename(oldTag: String, newTag: String) async throws {
        let encodedTag = oldTag
            .replacingOccurrences(of: "/", with: "|")
            .addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? oldTag

        var request = URLRequest(url: baseURL.appending(path: "tag/\(encodedTag)"))
        request.httpMethod = "PUT"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try JSONEncoder().encode(TagRenameRequestDTO(newTag: newTag))

        let (data, response) = try await client.send(request)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }
    }
}
