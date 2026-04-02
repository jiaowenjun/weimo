import Foundation
import Testing
@testable import weimo

struct MemoServiceTests {
    @Test func decodeMemoIDAcceptsRawJSONNumber() throws {
        let id = try LiveMemoService.decodeMemoID(from: Data("42".utf8))

        #expect(id == 42)
    }

    @Test func decodeMemoIDRejectsLegacyWrappedPayload() {
        do {
            _ = try LiveMemoService.decodeMemoID(from: Data(#"{"id":42}"#.utf8))
            Issue.record("Expected wrapped memo id payload to be rejected")
        } catch is DecodingError {
            #expect(true)
        } catch {
            Issue.record("Expected DecodingError, got \(type(of: error))")
        }
    }
}
