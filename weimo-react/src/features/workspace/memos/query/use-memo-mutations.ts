"use client";

import { useMutation, useQueryClient } from "@tanstack/react-query";

import { memoService } from "@/features/workspace/memos/api/memo.service";
import {
  removeMemoCacheEntry,
  syncMemoCacheEntry,
} from "@/features/workspace/memos/query/memo-cache";
import type { Memo, MemoPayload } from "@/features/workspace/model/workspace.types";
import { invalidateWorkspace } from "@/features/workspace/query/invalidate-workspace";

function haveSameTagSet(left: string[], right: string[]) {
  if (left.length !== right.length) {
    return false;
  }

  const rightSet = new Set(right);
  return left.every((tag) => rightSet.has(tag));
}

export function useCreateMemoMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MemoPayload) => memoService.create(payload),
    onSuccess: () => {
      invalidateWorkspace(queryClient);
    },
  });
}

export function useUpdateMemoMutation(memo: Memo) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MemoPayload) => memoService.update(memo.id, payload),
    onSuccess: (_id, payload) => {
      syncMemoCacheEntry(queryClient, {
        ...memo,
        content: payload.content,
        tags: payload.tags,
        updatedAt: new Date().toISOString(),
      });

      invalidateWorkspace(queryClient, {
        memos: false,
        stats: true,
        tagTree: !haveSameTagSet(memo.tags, payload.tags),
      });
    },
  });
}

export function useDeleteMemoMutation(memo: Memo) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => memoService.remove(memo.id),
    onSuccess: () => {
      removeMemoCacheEntry(queryClient, memo.id);

      invalidateWorkspace(queryClient, {
        memos: false,
        stats: true,
        tagTree: true,
      });
    },
  });
}
