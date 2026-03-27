"use client";

import { useInfiniteQuery, useQueryClient } from "@tanstack/react-query";

import { useSessionStore } from "@/features/auth/store/session.store";
import { memoService } from "@/features/workspace/memos/api/memo.service";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type {
  MemoFilters,
  MemoSearchPage,
} from "@/features/workspace/model/workspace.types";

export function useMemoInfiniteList(
  filters: MemoFilters,
  pageSize: number,
  enabled = true,
) {
  const token = useSessionStore((state) => state.accessToken);
  const hydrated = useSessionStore((state) => state.hydrated);
  const queryClient = useQueryClient();

  return useInfiniteQuery({
    queryKey: memoKeys.list(filters, pageSize),
    queryFn: async ({ pageParam }) => {
      const page = await memoService.search(filters, pageParam, pageSize);

      for (const memo of page.items) {
        queryClient.setQueryData(memoKeys.detail(memo.id), memo);
      }

      return page;
    },
    initialPageParam: null as string | null,
    getNextPageParam: (lastPage: MemoSearchPage) => lastPage.nextCursor ?? undefined,
    enabled: enabled && hydrated && Boolean(token),
  });
}
