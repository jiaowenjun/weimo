import Foundation

protocol TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO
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
}
