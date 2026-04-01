import Foundation

protocol AuthService {
    func register(_ request: RegisterRequest) async throws -> CurrentUser
    func login(_ request: LoginRequest) async throws -> TokenResponse
}

struct LiveAuthService: AuthService {
    let baseURL: URL
    let session: URLSession

    func register(_ request: RegisterRequest) async throws -> CurrentUser {
        var urlRequest = URLRequest(url: baseURL.appending(path: "auth/register"))
        urlRequest.httpMethod = "POST"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Accept")
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        urlRequest.httpBody = try JSONEncoder().encode(request)

        let (data, response) = try await session.data(for: urlRequest)

        guard let httpResponse = response as? HTTPURLResponse else {
            throw URLError(.badServerResponse)
        }

        guard 200..<300 ~= httpResponse.statusCode else {
            throw AuthHTTPError(statusCode: httpResponse.statusCode, data: data)
        }

        return try JSONDecoder().decode(CurrentUser.self, from: data)
    }

    func login(_ request: LoginRequest) async throws -> TokenResponse {
        var urlRequest = URLRequest(url: baseURL.appending(path: "auth/login"))
        urlRequest.httpMethod = "POST"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Accept")
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        urlRequest.httpBody = try JSONEncoder().encode(request)

        let (data, response) = try await session.data(for: urlRequest)

        guard let httpResponse = response as? HTTPURLResponse else {
            throw URLError(.badServerResponse)
        }

        guard 200..<300 ~= httpResponse.statusCode else {
            throw AuthHTTPError(statusCode: httpResponse.statusCode, data: data)
        }

        return try JSONDecoder().decode(TokenResponse.self, from: data)
    }
}
