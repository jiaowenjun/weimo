"use client";

import { useQuery, useQueryClient } from "@tanstack/react-query";

import { useSessionStore } from "@/features/auth/store/session.store";
import { memoService } from "@/features/workspace/memos/api/memo.service";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type { MemoId } from "@/features/workspace/model/workspace.types";

export function useMemoQuery(id: MemoId, enabled = true) {
  const token = useSessionStore((state) => state.accessToken);
  const hydrated = useSessionStore((state) => state.hydrated);

  return useQuery({
    queryKey: memoKeys.detail(id),
    queryFn: () => memoService.getOne(id),
    enabled: enabled && hydrated && Boolean(token),
  });
}

export function useMemosQuery(ids: MemoId[], enabled = true) {
  const token = useSessionStore((state) => state.accessToken);
  const hydrated = useSessionStore((state) => state.hydrated);
  const queryClient = useQueryClient();

  return useQuery({
    queryKey: memoKeys.batch(ids),
    queryFn: async () => {
      const memos = await memoService.getMany(ids);

      for (const memo of memos) {
        queryClient.setQueryData(memoKeys.detail(memo.id), memo);
      }

      return memos;
    },
    enabled: enabled && hydrated && Boolean(token) && ids.length > 0,
  });
}
