import Foundation
import Testing
@testable import weimo

struct UtcArrayDecodingTests {
    @Test func standardNineElementArrayDecodes() throws {
        let json = """
        {"id":1,"ct_utc":[2026,87,9,30,0,0,0,0,0],"mt_utc":[2026,87,10,0,0,0,0,0,0],"tags":["写作"],"content":"test"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        #expect(memo.id == 1)
        #expect(memo.content == "test")

        let calendar = Calendar(identifier: .gregorian)
        let utc = TimeZone(identifier: "UTC")!
        let components = calendar.dateComponents(in: utc, from: memo.updatedAt)
        #expect(components.year == 2026)
        #expect(components.month == 3)
        #expect(components.day == 28)
        #expect(components.hour == 10)
        #expect(components.minute == 0)
    }

    /// 无 offset 等尾部字段时，按 0 偏移解析（至少含 year…second）
    @Test func shortArrayWithoutOffsetFieldsParses() throws {
        let json = """
        {"id":2,"ct_utc":[2026,86,8,30,0,0],"mt_utc":[2026,86,20,15,0,0],"tags":[],"content":"short"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)
        #expect(memo.updatedAt.timeIntervalSince1970 > 0)
    }

    @Test func invalidMtUTCFallsBackToCtUTC() throws {
        let json = """
        {"id":3,"ct_utc":[2026,87,9,0,0,0,0,0,0],"mt_utc":[2026],"tags":[],"content":"fallback"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        let calendar = Calendar(identifier: .gregorian)
        let utc = TimeZone(identifier: "UTC")!
        let components = calendar.dateComponents(in: utc, from: memo.updatedAt)
        #expect(components.hour == 9)
        #expect(components.minute == 0)
    }

    @Test func bothInvalidArraysFallBackToCurrentDate() throws {
        let json = """
        {"id":4,"ct_utc":[2026,0,12,0,0,0,0,0,0],"mt_utc":[2026,500,0,0,0,0,0,0,0],"tags":[],"content":"nil"}
        """
        let dto = try JSONDecoder().decode(MemoDTO.self, from: Data(json.utf8))
        let memo = ReadingMemo(dto: dto)

        let delta = abs(memo.updatedAt.timeIntervalSinceNow)
        #expect(delta < 2)
    }
}
