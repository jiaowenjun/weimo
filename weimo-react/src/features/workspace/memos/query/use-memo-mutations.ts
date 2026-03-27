"use client";

import { useMutation, useQueryClient } from "@tanstack/react-query";

import { memoService } from "@/features/workspace/memos/api/memo.service";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type { MemoId, MemoPayload } from "@/features/workspace/model/workspace.types";
import { invalidateWorkspace } from "@/features/workspace/query/invalidate-workspace";

export function useCreateMemoMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MemoPayload) => memoService.create(payload),
    onSuccess: () => {
      invalidateWorkspace(queryClient);
    },
  });
}

export function useUpdateMemoMutation(id: MemoId) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MemoPayload) => memoService.update(id, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: memoKeys.detail(id) });
      invalidateWorkspace(queryClient);
    },
  });
}

export function useDeleteMemoMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: MemoId) => memoService.remove(id),
    onSuccess: () => {
      invalidateWorkspace(queryClient);
    },
  });
}
