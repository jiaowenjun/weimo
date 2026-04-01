"use client";

import { useQuery, useQueryClient } from "@tanstack/react-query";

import { useAuthQueryEnabled } from "@/features/auth/hooks/use-auth-query-enabled";
import { memoService } from "@/features/workspace/memos/api/memo.service";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type { MemoId } from "@/features/workspace/model/workspace.types";

export function useMemoQuery(id: MemoId, enabled = true) {
  const queryEnabled = useAuthQueryEnabled(enabled);

  return useQuery({
    queryKey: memoKeys.detail(id),
    queryFn: () => memoService.getOne(id),
    enabled: queryEnabled,
  });
}

export function useMemosQuery(ids: MemoId[], enabled = true) {
  const queryEnabled = useAuthQueryEnabled(enabled);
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
    enabled: queryEnabled && ids.length > 0,
  });
}
