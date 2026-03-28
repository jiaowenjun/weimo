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
            LazyVStack(spacing: 20) {
                GlassEffectContainer(spacing: 20) {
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
                        LazyVStack(spacing: 20) {
                            ForEach(sessionStore.readingMemos) { memo in
                                ReadingCardView(text: memo.content, timestamp: memo.updatedAt)
                                    .onAppear {
                                        loadMoreIfNeeded(for: memo)
                                    }
                            }
                        }
                    }
                }
                .frame(maxWidth: 760)
                .frame(maxWidth: .infinity)

                if !sessionStore.readingMemos.isEmpty {
                    paginationFooter
                        .frame(maxWidth: 760)
                        .frame(maxWidth: .infinity)
                }
            }
            .padding(.horizontal, 28)
            .padding(.vertical, 36)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .id(sessionStore.selectedTag)
    }

    private func reloadReadingMemos() {
        Task {
            await sessionStore.loadFirstPageReadingMemos()
        }
    }

    private func loadMoreIfNeeded(for memo: ReadingMemo) {
        guard memo.id == sessionStore.readingMemos.last?.id else {
            return
        }

        Task {
            await sessionStore.loadMoreReadingMemos()
        }
    }

    @ViewBuilder
    private var paginationFooter: some View {
        if sessionStore.isLoadingMoreReadingMemos {
            ProgressView("加载更多…")
                .controlSize(.small)
                .foregroundStyle(.secondary)
        } else if sessionStore.readingMemosLoadMoreError != nil {
            Button("重试加载更多", action: retryLoadMoreReadingMemos)
        } else if !sessionStore.hasMoreReadingMemos {
            Text("已加载全部笔记")
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
    }

    private func retryLoadMoreReadingMemos() {
        Task {
            await sessionStore.retryLoadMoreReadingMemos()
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
