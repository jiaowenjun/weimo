import type { QueryClient } from "@tanstack/react-query";

import { remapMemoTagPath } from "@/features/workspace/memos/query/memo-cache-filters";
import {
  prependMemoListData,
  transformMemoArray,
  transformMemoListData,
} from "@/features/workspace/memos/query/memo-cache-list-data";
import {
  isMemo,
  isMemoArray,
  isMemoBatchKey,
  isMemoDetailKey,
  isMemoInfiniteData,
  isMemoListKey,
} from "@/features/workspace/memos/query/memo-cache-query-data";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type {
  Memo,
  MemoId,
} from "@/features/workspace/model/workspace.types";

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

export { memoMatchesFilters } from "@/features/workspace/memos/query/memo-cache-filters";

export function insertMemoCacheEntry(queryClient: QueryClient, memo: Memo) {
  queryClient.setQueryData(memoKeys.detail(memo.id), memo);

  for (const [queryKey, data] of queryClient.getQueriesData({ queryKey: memoKeys.all })) {
    if (isMemoBatchKey(queryKey) && isMemoArray(data) && queryKey[3].includes(memo.id)) {
      queryClient.setQueryData(
        queryKey,
        [memo, ...data.filter((item) => item.id !== memo.id)].sort((left, right) => right.id - left.id),
      );
      continue;
    }

    if (isMemoListKey(queryKey) && isMemoInfiniteData(data)) {
      const nextData = prependMemoListData(data, queryKey[3], memo);

      if (nextData !== data) {
        queryClient.setQueryData(queryKey, nextData);
      }
    }
  }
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
    const nextTags = Array.from(
      new Set(memo.tags.map((tag) => remapMemoTagPath(tag, oldTag, newTag))),
    );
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
