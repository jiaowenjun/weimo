import Foundation

protocol UserService {
    func fetchCurrentUser() async throws -> CurrentUser
    func fetchStats() async throws -> WorkspaceStats
}

struct LiveUserService: UserService {
    let client: AuthenticatedHTTPClient
    let baseURL: URL

    func fetchCurrentUser() async throws -> CurrentUser {
        var request = URLRequest(url: baseURL.appending(path: "me"))
        request.httpMethod = "GET"
        request.setValue("application/json", forHTTPHeaderField: "Accept")

        let (data, response) = try await client.send(request)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try JSONDecoder().decode(CurrentUser.self, from: data)
    }

    func fetchStats() async throws -> WorkspaceStats {
        var request = URLRequest(url: baseURL.appending(path: "me/stats"))
        request.httpMethod = "GET"
        request.setValue("application/json", forHTTPHeaderField: "Accept")

        let (data, response) = try await client.send(request)

        guard 200..<300 ~= response.statusCode else {
            throw AuthHTTPError(statusCode: response.statusCode, data: data)
        }

        return try JSONDecoder().decode(WorkspaceStats.self, from: data)
    }
}
