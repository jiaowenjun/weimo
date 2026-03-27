"use client";

import {
  useInfiniteQuery,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import { loginUser, registerUser } from "@/lib/api/auth";
import {
  createMemo,
  deleteMemo,
  getMe,
  getMemo,
  getMemos,
  getStats,
  getTagTree,
  searchMemos,
  updateMemo,
} from "@/lib/api/weimo";
import type {
  Memo,
  MemoId,
  MemoPayload,
  MemoSearchPage,
  MemoSearchQuery,
  UserCreate,
  UserLogin,
} from "@/lib/types";
import { useAuthStore } from "@/store/auth-store";

export const queryKeys = {
  me: ["me"] as const,
  stats: ["stats"] as const,
  tagTree: ["tag-tree"] as const,
  memoSearch: (search: MemoSearchQuery, pageSize: number) =>
    ["memo-search", search, pageSize] as const,
  memos: (ids: MemoId[]) => ["memos", ids] as const,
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

export function useMemoSearchInfiniteQuery(
  search: MemoSearchQuery,
  pageSize: number,
  enabled = true,
) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);
  const queryClient = useQueryClient();

  return useInfiniteQuery({
    queryKey: queryKeys.memoSearch(search, pageSize),
    queryFn: async ({ pageParam }) => {
      const page = await searchMemos(search, pageParam, pageSize);

      for (const memo of page.items) {
        queryClient.setQueryData(queryKeys.memo(memo.id), memo);
      }

      return page;
    },
    initialPageParam: null as string | null,
    getNextPageParam: (lastPage: MemoSearchPage) => lastPage.nextCursor ?? undefined,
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

export function useMemosQuery(ids: MemoId[], enabled = true) {
  const token = useAuthStore((state) => state.accessToken);
  const hydrated = useAuthStore((state) => state.hydrated);
  const queryClient = useQueryClient();

  return useQuery({
    queryKey: queryKeys.memos(ids),
    queryFn: async () => {
      const memos = await getMemos(ids);
      const memosById = new Map<MemoId, Memo>(memos.map((memo) => [memo.id, memo]));
      const orderedMemos = ids.flatMap((id) => {
        const memo = memosById.get(id);
        return memo ? [memo] : [];
      });

      for (const memo of orderedMemos) {
        queryClient.setQueryData(queryKeys.memo(memo.id), memo);
      }

      return orderedMemos;
    },
    enabled: enabled && hydrated && Boolean(token) && ids.length > 0,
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
  queryClient.invalidateQueries({ queryKey: ["memo-search"] });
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
