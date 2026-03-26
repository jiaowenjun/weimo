import XCTest
@testable import WeimoMac

@MainActor
final class AppSettingsAndSessionTests: XCTestCase {
    func testSettingsPersistAndLoad() {
        let suiteName = "weimo-tests-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defer { defaults.removePersistentDomain(forName: suiteName) }

        let settings = AppSettings(
            serverBaseURL: "http://localhost:8000",
            appearancePreference: .dark
        )
        settings.persist(to: defaults)

        XCTAssertEqual(AppSettings.load(from: defaults), settings)
    }

    func testSessionStorePersistsAndClearsToken() {
        let storage = InMemoryTokenStorage()
        let sessionStore = SessionStore(storage: storage)

        sessionStore.setAccessToken("abc123")
        XCTAssertEqual(sessionStore.accessToken, "abc123")
        XCTAssertEqual(storage.loadAccessToken(), "abc123")

        sessionStore.clear()
        XCTAssertNil(sessionStore.accessToken)
        XCTAssertNil(storage.loadAccessToken())
    }
}
