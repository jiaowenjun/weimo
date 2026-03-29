import SwiftUI

struct ReadingCardsView: View {
    let store: MemoListStore

    var body: some View {
        ScrollView {
            LazyVStack(spacing: 20) {
                VStack(spacing: 20) {
                    if store.isLoadingFirstPage {
                        ProgressView("加载笔记中…")
                            .foregroundStyle(.secondary)
                    } else if let error = store.firstPageError {
                        Text(error.userMessage)
                            .foregroundStyle(.red)
                            .fixedSize(horizontal: false, vertical: true)

                        Button("重试", action: reloadMemos)
                    } else if store.memos.isEmpty {
                        Text("暂无笔记")
                            .foregroundStyle(.secondary)
                    } else {
                        LazyVStack(spacing: 20) {
                            ForEach(store.memos) { memo in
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

                if !store.memos.isEmpty {
                    paginationFooter
                        .frame(maxWidth: 760)
                        .frame(maxWidth: .infinity)
                }
            }
            .padding(.horizontal, 28)
            .padding(.vertical, 36)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    private func reloadMemos() {
        Task {
            await store.loadFirstPage()
        }
    }

    private func loadMoreIfNeeded(for memo: ReadingMemo) {
        guard memo.id == store.memos.last?.id else { return }
        Task {
            await store.loadMore()
        }
    }

    @ViewBuilder
    private var paginationFooter: some View {
        if store.isLoadingMore {
            ProgressView("加载更多…")
                .controlSize(.small)
                .foregroundStyle(.secondary)
        } else if store.loadMoreError != nil {
            Button("重试加载更多", action: retryLoadMore)
        } else if !store.hasMore {
            Text("已加载全部笔记")
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
    }

    private func retryLoadMore() {
        Task {
            await store.retryLoadMore()
        }
    }
}

#Preview {
    let composition = AppComposition.mock()
    ReadingCardsView(store: MemoListStore(memoService: composition.memoService))
}
