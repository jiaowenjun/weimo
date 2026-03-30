"use client";

import { startTransition } from "react";

import { useMemoInfiniteList } from "@/features/workspace/memos/query/use-memo-infinite-list";
import type {
  Memo,
  MemoSearchPage,
  MemoSearchQuery,
} from "@/features/workspace/model/workspace.types";
import { useInfiniteList } from "@/shared/hooks/use-infinite-list";
import { MEMO_PAGE_SIZE } from "@/infra/constants";

export function useWorkspaceMemos(
  memoSearch: MemoSearchQuery,
  enabled: boolean,
) {
  const memoListQuery = useMemoInfiniteList(memoSearch, MEMO_PAGE_SIZE, enabled);
  const visibleMemos = useInfiniteList<Memo, MemoSearchPage>(memoListQuery.data);

  return {
    memoListQuery,
    visibleMemos,
    loadMore: () => {
      if (
        memoListQuery.hasNextPage &&
        !memoListQuery.isFetchingNextPage &&
        !memoListQuery.isFetchNextPageError
      ) {
        startTransition(() => {
          void memoListQuery.fetchNextPage();
        });
      }
    },
    retryLoadMore: () => {
      startTransition(() => {
        void memoListQuery.fetchNextPage();
      });
    },
  };
}
