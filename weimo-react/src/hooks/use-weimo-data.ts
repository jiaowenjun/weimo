export { useCurrentUserQuery } from "@/features/auth/query/use-current-user-query";
export { useLoginMutation } from "@/features/auth/query/use-login-mutation";
export { useRegisterMutation } from "@/features/auth/query/use-register-mutation";
export {
  useCreateMemoMutation,
  useDeleteMemoMutation,
  useUpdateMemoMutation,
} from "@/features/workspace/memos/query/use-memo-mutations";
export { useMemoInfiniteList as useMemoSearchInfiniteQuery } from "@/features/workspace/memos/query/use-memo-infinite-list";
export { useMemoQuery, useMemosQuery } from "@/features/workspace/memos/query/use-memo-query";
export { useWorkspaceStatsQuery as useStatsQuery } from "@/features/workspace/stats/query/use-workspace-stats-query";
export { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";

export const queryKeys = {
  me: ["auth", "current-user"] as const,
  stats: ["workspace", "stats"] as const,
  tagTree: ["workspace", "tag-tree"] as const,
  memoSearch: (search: unknown, pageSize: number) =>
    ["workspace", "memos", "list", search, pageSize] as const,
  memos: (ids: number[]) => ["workspace", "memos", "batch", ids] as const,
  memo: (id: number) => ["workspace", "memos", "detail", id] as const,
};
