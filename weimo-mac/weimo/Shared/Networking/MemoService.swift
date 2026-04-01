import Foundation

protocol MemoService {
    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO
    func create(_ request: MemoCreateRequestDTO) async throws -> Int
    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int
    func delete(id: Int) async throws -> Int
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

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        var urlRequest = URLRequest(url: baseURL.appending(path: "memo"))
        urlRequest.httpMethod = "POST"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Accept")
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        urlRequest.httpBody = try JSONEncoder().encode(request)

        let (data, response) = try await client.send(urlRequest)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try Self.decodeMemoId(from: data)
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        var urlRequest = URLRequest(url: baseURL.appending(path: "memo/\(id)"))
        urlRequest.httpMethod = "PUT"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Accept")
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        urlRequest.httpBody = try JSONEncoder().encode(request)

        let (data, response) = try await client.send(urlRequest)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try Self.decodeMemoId(from: data)
    }

    func delete(id: Int) async throws -> Int {
        var urlRequest = URLRequest(url: baseURL.appending(path: "memo/\(id)"))
        urlRequest.httpMethod = "DELETE"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Accept")

        let (data, response) = try await client.send(urlRequest)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try Self.decodeMemoId(from: data)
    }

    private static func decodeMemoId(from data: Data) throws -> Int {
        if let id = try? JSONDecoder().decode(Int.self, from: data) {
            return id
        }
        struct Wrapper: Decodable {
            let id: Int
        }
        return try JSONDecoder().decode(Wrapper.self, from: data).id
    }
}
