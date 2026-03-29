import Foundation

protocol MemoService {
    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO
}

struct LiveMemoService: MemoService {
    let client: AuthenticatedHTTPClient
    let baseURL: URL

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        var urlRequest = URLRequest(url: baseURL.appending(path: "memo/search"))
        urlRequest.httpMethod = "POST"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Accept")
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        urlRequest.httpBody = try JSONEncoder().encode(request)

        let (data, response) = try await client.send(urlRequest)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try JSONDecoder().decode(MemoSearchPageDTO.self, from: data)
    }
}
