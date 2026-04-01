import type { InfiniteData, QueryClient, QueryKey } from "@tanstack/react-query";

import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type {
  Memo,
  MemoDateFilter,
  MemoFilters,
  MemoId,
  MemoSearchPage,
} from "@/features/workspace/model/workspace.types";

function isMemo(value: unknown): value is Memo {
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

function isMemoArray(value: unknown): value is Memo[] {
  return Array.isArray(value) && value.every(isMemo);
}

function isMemoListKey(queryKey: QueryKey): queryKey is ReturnType<typeof memoKeys.list> {
  return queryKey[0] === "workspace" && queryKey[1] === "memos" && queryKey[2] === "list";
}

function isMemoDetailKey(queryKey: QueryKey): queryKey is ReturnType<typeof memoKeys.detail> {
  return queryKey[0] === "workspace" && queryKey[1] === "memos" && queryKey[2] === "detail";
}

function isMemoBatchKey(queryKey: QueryKey): queryKey is ReturnType<typeof memoKeys.batch> {
  return queryKey[0] === "workspace" && queryKey[1] === "memos" && queryKey[2] === "batch";
}

function isMemoInfiniteData(value: unknown): value is InfiniteData<MemoSearchPage, unknown> {
  if (!value || typeof value !== "object") {
    return false;
  }

  const candidate = value as Partial<InfiniteData<MemoSearchPage, unknown>>;
  return Array.isArray(candidate.pages) && Array.isArray(candidate.pageParams);
}

function matchesDateFilter(memo: Memo, filter?: MemoDateFilter) {
  if (!filter) {
    return true;
  }

  const createdAt = new Date(memo.createdAt);
  if (Number.isNaN(createdAt.getTime())) {
    return false;
  }

  const year = createdAt.getUTCFullYear();
  const month = createdAt.getUTCMonth() + 1;
  const day = createdAt.getUTCDate();

  if (filter.kind === "day") {
    return year === filter.year && month === filter.month && day === filter.day;
  }

  if (filter.kind === "month") {
    return year === filter.year && month === filter.month;
  }

  return year === filter.year;
}

function matchesTagFilter(memo: Memo, tag?: string) {
  const trimmed = tag?.trim();
  if (!trimmed) {
    return true;
  }

  const prefix = `${trimmed}/`;
  return memo.tags.some((memoTag) => memoTag === trimmed || memoTag.startsWith(prefix));
}

function matchesTextFilter(memo: Memo, contains?: string) {
  const trimmed = contains?.trim();
  if (!trimmed) {
    return true;
  }

  return memo.content.includes(trimmed);
}

export function memoMatchesFilters(memo: Memo, filters: MemoFilters) {
  return (
    matchesTagFilter(memo, filters.tag) &&
    matchesTextFilter(memo, filters.text?.contains) &&
    matchesDateFilter(memo, filters.created_at)
  );
}

function transformMemoArray(
  items: Memo[],
  transform: (memo: Memo) => Memo | undefined,
) {
  let changed = false;
  const nextItems: Memo[] = [];

  for (const memo of items) {
    const nextMemo = transform(memo);

    if (nextMemo === undefined) {
      changed = true;
      continue;
    }

    if (nextMemo !== memo) {
      changed = true;
    }

    nextItems.push(nextMemo);
  }

  return {
    changed,
    nextItems,
  };
}

function transformMemoListData(
  data: InfiniteData<MemoSearchPage, unknown>,
  filters: MemoFilters,
  transform: (memo: Memo) => Memo | undefined,
) {
  let changed = false;
  let removedCount = 0;

  const nextPages = data.pages.map((page) => {
    let pageChanged = false;
    const nextItems: Memo[] = [];

    for (const memo of page.items) {
      const nextMemo = transform(memo);

      if (nextMemo === undefined || !memoMatchesFilters(nextMemo, filters)) {
        pageChanged = true;
        removedCount += 1;
        continue;
      }

      if (nextMemo !== memo) {
        pageChanged = true;
      }

      nextItems.push(nextMemo);
    }

    if (!pageChanged) {
      return page;
    }

    changed = true;
    return {
      ...page,
      items: nextItems,
    };
  });

  if (!changed) {
    return data;
  }

  if (removedCount === 0) {
    return {
      ...data,
      pages: nextPages,
    };
  }

  return {
    ...data,
    pages: nextPages.map((page) => ({
      ...page,
      totalCount: Math.max(page.totalCount - removedCount, 0),
    })),
  };
}

function transformCachedMemos(
  queryClient: QueryClient,
  transform: (memo: Memo) => Memo | undefined,
) {
  const detailIdsToRemove = new Set<MemoId>();

  for (const [queryKey, data] of queryClient.getQueriesData({ queryKey: memoKeys.all })) {
    if (isMemoDetailKey(queryKey) && isMemo(data)) {
      const nextMemo = transform(data);

      if (nextMemo === undefined) {
        detailIdsToRemove.add(data.id);
        continue;
      }

      if (nextMemo !== data) {
        queryClient.setQueryData(queryKey, nextMemo);
      }

      continue;
    }

    if (isMemoBatchKey(queryKey) && isMemoArray(data)) {
      const { changed, nextItems } = transformMemoArray(data, transform);

      if (changed) {
        queryClient.setQueryData(queryKey, nextItems);
      }

      continue;
    }

    if (isMemoListKey(queryKey) && isMemoInfiniteData(data)) {
      const nextData = transformMemoListData(data, queryKey[3], transform);

      if (nextData !== data) {
        queryClient.setQueryData(queryKey, nextData);
      }
    }
  }

  for (const detailId of detailIdsToRemove) {
    queryClient.removeQueries({
      queryKey: memoKeys.detail(detailId),
      exact: true,
    });
  }
}

function remapTagPath(tag: string, oldTag: string, newTag: string) {
  if (tag === oldTag) {
    return newTag;
  }

  const oldPrefix = `${oldTag}/`;
  if (tag.startsWith(oldPrefix)) {
    return `${newTag}${tag.slice(oldTag.length)}`;
  }

  return tag;
}

export function syncMemoCacheEntry(queryClient: QueryClient, memo: Memo) {
  transformCachedMemos(queryClient, (current) => (current.id === memo.id ? memo : current));
}

export function removeMemoCacheEntry(queryClient: QueryClient, id: MemoId) {
  transformCachedMemos(queryClient, (current) => (current.id === id ? undefined : current));
}

export function renameMemoTagInCache(
  queryClient: QueryClient,
  oldTag: string,
  newTag: string,
) {
  transformCachedMemos(queryClient, (memo) => {
    const nextTags = Array.from(new Set(memo.tags.map((tag) => remapTagPath(tag, oldTag, newTag))));
    const unchanged =
      nextTags.length === memo.tags.length &&
      nextTags.every((tag, index) => tag === memo.tags[index]);

    if (unchanged) {
      return memo;
    }

    return {
      ...memo,
      tags: nextTags,
    };
  });
}
