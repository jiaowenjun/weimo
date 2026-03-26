"use client";

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { loginUser, registerUser } from "@/lib/api/auth";
import {
  createMemo,
  deleteMemo,
  getMe,
  getMemo,
  getMemoIds,
  getStats,
  getTagTree,
  updateMemo,
} from "@/lib/api/weimo";
import type {
  MemoId,
  MemoPayload,
  MemoSearchQuery,
  UserCreate,
  UserLogin,
} from "@/lib/types";
import { useAuthStore } from "@/store/auth-store";

export const queryKeys = {
  me: ["me"] as const,
  stats: ["stats"] as const,
  tagTree: ["tag-tree"] as const,
  memoIds: (search: MemoSearchQuery) => ["memo-ids", search] as const,
  memo: (id: MemoId) => ["memo", id] as const,
};

export function useCurrentUserQuery(enabled = true) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);

  return useQuery({
    queryKey: queryKeys.me,
    queryFn: getMe,
    enabled: enabled && hydrated && Boolean(token),
  });
}

export function useStatsQuery(enabled = true) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);

  return useQuery({
    queryKey: queryKeys.stats,
    queryFn: getStats,
    enabled: enabled && hydrated && Boolean(token),
  });
}

export function useTagTreeQuery(enabled = true) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);

  return useQuery({
    queryKey: queryKeys.tagTree,
    queryFn: getTagTree,
    enabled: enabled && hydrated && Boolean(token),
  });
}

export function useMemoIdsQuery(search: MemoSearchQuery, enabled = true) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);

  return useQuery({
    queryKey: queryKeys.memoIds(search),
    queryFn: () => getMemoIds(search),
    enabled: enabled && hydrated && Boolean(token),
  });
}

export function useMemoQuery(id: MemoId, enabled = true) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);

  return useQuery({
    queryKey: queryKeys.memo(id),
    queryFn: () => getMemo(id),
    enabled: enabled && hydrated && Boolean(token),
  });
}

export function useLoginMutation() {
  const queryClient = useQueryClient();
  const setAccessToken = useAuthStore((state) => state.setAccessToken);

  return useMutation({
    mutationFn: (input: UserLogin) => loginUser(input),
    onSuccess: (token) => {
      setAccessToken(token);
      queryClient.invalidateQueries();
    },
  });
}

export function useRegisterMutation() {
  return useMutation({
    mutationFn: (input: UserCreate) => registerUser(input),
  });
}

function invalidateWorkspace(queryClient: ReturnType<typeof useQueryClient>) {
  queryClient.invalidateQueries({ queryKey: queryKeys.stats });
  queryClient.invalidateQueries({ queryKey: queryKeys.tagTree });
  queryClient.invalidateQueries({ queryKey: ["memo-ids"] });
  queryClient.invalidateQueries({ queryKey: ["memo"] });
}

export function useCreateMemoMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MemoPayload) => createMemo(payload),
    onSuccess: () => {
      invalidateWorkspace(queryClient);
    },
  });
}

export function useUpdateMemoMutation(id: MemoId) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MemoPayload) => updateMemo(id, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.memo(id) });
      invalidateWorkspace(queryClient);
    },
  });
}

export function useDeleteMemoMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: MemoId) => deleteMemo(id),
    onSuccess: () => {
      invalidateWorkspace(queryClient);
    },
  });
}
