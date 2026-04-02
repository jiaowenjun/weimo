"use client";

import type { InfiniteData, QueryKey } from "@tanstack/react-query";

import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type {
  Memo,
  MemoSearchPage,
} from "@/features/workspace/model/workspace.types";

export type MemoListQueryKey = ReturnType<typeof memoKeys.list>;
export type MemoDetailQueryKey = ReturnType<typeof memoKeys.detail>;
export type MemoBatchQueryKey = ReturnType<typeof memoKeys.batch>;

export function isMemo(value: unknown): value is Memo {
  if (!value || typeof value !== "object") {
    return false;
  }

  const candidate = value as Partial<Memo>;

  return (
    typeof candidate.id === "number" &&
    typeof candidate.content === "string" &&
    typeof candidate.createdAt === "string" &&
    typeof candidate.updatedAt === "string" &&
    Array.isArray(candidate.tags)
  );
}

export function isMemoArray(value: unknown): value is Memo[] {
  return Array.isArray(value) && value.every(isMemo);
}

export function isMemoListKey(queryKey: QueryKey): queryKey is MemoListQueryKey {
  return queryKey[0] === "workspace" && queryKey[1] === "memos" && queryKey[2] === "list";
}

export function isMemoDetailKey(queryKey: QueryKey): queryKey is MemoDetailQueryKey {
  return queryKey[0] === "workspace" && queryKey[1] === "memos" && queryKey[2] === "detail";
}

export function isMemoBatchKey(queryKey: QueryKey): queryKey is MemoBatchQueryKey {
  return queryKey[0] === "workspace" && queryKey[1] === "memos" && queryKey[2] === "batch";
}

export function isMemoInfiniteData(value: unknown): value is InfiniteData<MemoSearchPage, unknown> {
  if (!value || typeof value !== "object") {
    return false;
  }

  const candidate = value as Partial<InfiniteData<MemoSearchPage, unknown>>;
  return Array.isArray(candidate.pages) && Array.isArray(candidate.pageParams);
}
