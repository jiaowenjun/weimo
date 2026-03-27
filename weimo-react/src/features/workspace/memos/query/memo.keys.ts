import type { MemoFilters, MemoId } from "@/features/workspace/model/workspace.types";

export const memoKeys = {
  all: ["workspace", "memos"] as const,
  list: (filters: MemoFilters, pageSize: number) =>
    [...memoKeys.all, "list", filters, pageSize] as const,
  detail: (id: MemoId) => [...memoKeys.all, "detail", id] as const,
  batch: (ids: MemoId[]) => [...memoKeys.all, "batch", ids] as const,
};
