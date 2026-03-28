//
//  ReadingCardsView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ReadingCardsView: View {
    let sessionStore: SessionStore

    var body: some View {
        ScrollView {
            GlassEffectContainer(spacing: 20) {
                VStack(spacing: 20) {
                    if sessionStore.isLoadingReadingMemos {
                        ProgressView("加载笔记中…")
                            .foregroundStyle(.secondary)
                    } else if let readingMemosError = sessionStore.readingMemosError {
                        Text(readingMemosError)
                            .foregroundStyle(.red)
                            .fixedSize(horizontal: false, vertical: true)

                        Button("重试", action: reloadReadingMemos)
                    } else if sessionStore.readingMemos.isEmpty {
                        Text("暂无笔记")
                            .foregroundStyle(.secondary)
                    } else {
                        ForEach(sessionStore.readingMemos) { memo in
                            ReadingCardView(text: memo.content, timestamp: memo.updatedAt)
                        }
                    }
                }
            }
            .frame(maxWidth: 760)
            .frame(maxWidth: .infinity)
            .padding(.horizontal, 28)
            .padding(.vertical, 36)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    private func reloadReadingMemos() {
        Task {
            await sessionStore.loadFirstPageReadingMemos()
        }
    }
}

#Preview {
    ReadingCardsView(
        sessionStore: SessionStore(
            configuration: AppConfiguration(
                apiBaseURL: AppConfiguration.defaultAPIBaseURL,
                usesMockAuthentication: true,
                mockUser: CurrentUser(username: "preview-user", nickname: "预览用户")
            )
        )
    )
}
