import XCTest
@testable import WeimoMac

final class WeimoAPITests: XCTestCase {
    override func setUp() {
        super.setUp()
        MockURLProtocol.requestHandler = nil
    }

    override func tearDown() {
        MockURLProtocol.requestHandler = nil
        super.tearDown()
    }

    @MainActor
    func test401TriggersRefreshAndReplay() async throws {
        let storage = InMemoryTokenStorage(token: "expired-token")
        let sessionStore = SessionStore(storage: storage)
        let session = makeSession()
        let baseURL = "http://127.0.0.1:8000"
        var meRequestCount = 0

        MockURLProtocol.requestHandler = { request in
            let path = request.url?.path ?? ""

            if path == "/me" {
                meRequestCount += 1
                let token = request.value(forHTTPHeaderField: "Authorization")
                if token == "Bearer expired-token" {
                    return Self.makeResponse(
                        request: request,
                        statusCode: 401,
                        body: #"{"detail":"expired"}"#
                    )
                }

                XCTAssertEqual(token, "Bearer fresh-token")
                return Self.makeResponse(
                    request: request,
                    statusCode: 200,
                    body: #"{"username":"demo","nickname":"Demo"}"#
                )
            }

            if path == "/auth/refresh" {
                return Self.makeResponse(
                    request: request,
                    statusCode: 200,
                    body: #"{"token":"fresh-token","token_type":"Bearer"}"#
                )
            }

            XCTFail("Unexpected request path: \(path)")
            return Self.makeResponse(request: request, statusCode: 500, body: "")
        }

        let api = WeimoAPI(
            sessionStore: sessionStore,
            baseURLProvider: { baseURL },
            session: session
        )

        let user = try await api.getCurrentUser()
        XCTAssertEqual(user.nickname, "Demo")
        XCTAssertEqual(sessionStore.accessToken, "fresh-token")
        XCTAssertEqual(meRequestCount, 2)
    }

    @MainActor
    func testBaseURLFallsBackWhenConfiguredWithAPIPath() async throws {
        let storage = InMemoryTokenStorage(token: nil)
        let sessionStore = SessionStore(storage: storage)
        let session = makeSession()
        var requestedPaths: [String] = []

        MockURLProtocol.requestHandler = { request in
            let path = request.url?.path ?? ""
            requestedPaths.append(path)

            if path == "/api/auth/login" {
                return Self.makeResponse(request: request, statusCode: 404, body: "")
            }

            if path == "/auth/login" {
                return Self.makeResponse(
                    request: request,
                    statusCode: 200,
                    body: #"{"token":"fresh-token","token_type":"Bearer"}"#
                )
            }

            XCTFail("Unexpected request path: \(path)")
            return Self.makeResponse(request: request, statusCode: 500, body: "")
        }

        let api = WeimoAPI(
            sessionStore: sessionStore,
            baseURLProvider: { "http://127.0.0.1:8000/api" },
            session: session
        )

        try await api.login(username: "demo", password: "password")
        XCTAssertEqual(sessionStore.accessToken, "fresh-token")
        XCTAssertEqual(requestedPaths, ["/api/auth/login", "/auth/login"])
    }

    private func makeSession() -> URLSession {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [MockURLProtocol.self]
        configuration.httpCookieAcceptPolicy = .always
        configuration.httpShouldSetCookies = true
        configuration.httpCookieStorage = HTTPCookieStorage()
        return URLSession(configuration: configuration)
    }

    private static func makeResponse(
        request: URLRequest,
        statusCode: Int,
        body: String
    ) -> (HTTPURLResponse, Data) {
        (
            HTTPURLResponse(
                url: request.url ?? URL(string: "http://127.0.0.1")!,
                statusCode: statusCode,
                httpVersion: nil,
                headerFields: ["Content-Type": "application/json"]
            )!,
            Data(body.utf8)
        )
    }
}

private final class MockURLProtocol: URLProtocol {
    nonisolated(unsafe) static var requestHandler: ((URLRequest) throws -> (HTTPURLResponse, Data))?

    override class func canInit(with request: URLRequest) -> Bool {
        true
    }

    override class func canonicalRequest(for request: URLRequest) -> URLRequest {
        request
    }

    override func startLoading() {
        guard let handler = Self.requestHandler else {
            client?.urlProtocol(self, didFailWithError: URLError(.badServerResponse))
            return
        }

        do {
            let (response, data) = try handler(request)
            client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
            client?.urlProtocol(self, didLoad: data)
            client?.urlProtocolDidFinishLoading(self)
        } catch {
            client?.urlProtocol(self, didFailWithError: error)
        }
    }

    override func stopLoading() {}
}
