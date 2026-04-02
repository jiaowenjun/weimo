import Foundation
import Testing
@testable import weimo

struct TagRenameRequestDTOTests {
    @Test func encodesBackendFieldName() throws {
        let request = TagRenameRequestDTO(newTag: "work/backend")

        let data = try JSONEncoder().encode(request)
        let payload = try #require(JSONSerialization.jsonObject(with: data) as? [String: String])

        #expect(payload["new_tag"] == "work/backend")
        #expect(payload["newTag"] == nil)
    }
}
