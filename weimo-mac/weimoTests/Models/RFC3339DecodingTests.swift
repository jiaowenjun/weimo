import Foundation
import Testing
@testable import weimo

struct RFC3339DecodingTests {
    @Test func standardISO8601ParsedCorrectly() throws {
        let json = """
        {"id":1,"ct_utc":"2026-03-28T09:30:00Z","mt_utc":"2026-03-28T10:00:00Z","tags":["写作"],"content":"test"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        #expect(memo.id == 1)
        #expect(memo.content == "test")
        #expect(memo.updatedAt != nil)

        let calendar = Calendar(identifier: .gregorian)
        let components = calendar.dateComponents(in: TimeZone(identifier: "UTC")!, from: memo.updatedAt!)
        #expect(components.year == 2026)
        #expect(components.month == 3)
        #expect(components.day == 28)
        #expect(components.hour == 10)
        #expect(components.minute == 0)
    }

    @Test func iso8601WithFractionalSecondsParsedCorrectly() throws {
        let json = """
        {"id":2,"ct_utc":"2026-03-27T08:30:00.123Z","mt_utc":"2026-03-27T20:15:00.456Z","tags":[],"content":"frac"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        #expect(memo.updatedAt != nil)
    }

    @Test func invalidMtUTCFallsBackToCtUTC() throws {
        let json = """
        {"id":3,"ct_utc":"2026-03-28T09:00:00Z","mt_utc":"not-a-date","tags":[],"content":"fallback"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        #expect(memo.updatedAt != nil)

        let calendar = Calendar(identifier: .gregorian)
        let components = calendar.dateComponents(in: TimeZone(identifier: "UTC")!, from: memo.updatedAt!)
        #expect(components.hour == 9)
    }

    @Test func bothInvalidDatesReturnNil() throws {
        let json = """
        {"id":4,"ct_utc":"invalid","mt_utc":"also-invalid","tags":[],"content":"nil"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        #expect(memo.updatedAt == nil)
    }
}
