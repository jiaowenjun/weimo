//
//  CurrentUserTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Testing
@testable import weimo

struct CurrentUserTests {
    @Test func displayNamePrefersTrimmedNickname() {
        let user = CurrentUser(username: "wenjun", nickname: " 文均 ")
        #expect(user.displayName == "文均")
    }

    @Test func displayNameFallsBackToUsernameWhenNicknameIsBlank() {
        let user = CurrentUser(username: "wenjun", nickname: "   ")
        #expect(user.displayName == "wenjun")
    }
}
