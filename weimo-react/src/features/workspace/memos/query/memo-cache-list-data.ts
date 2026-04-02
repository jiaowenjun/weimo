"use client";

import type { InfiniteData } from "@tanstack/react-query";

import { memoMatchesFilters } from "@/features/workspace/memos/query/memo-cache-filters";
import type {
  Memo,
  MemoFilters,
  MemoSearchPage,
} from "@/features/workspace/model/workspace.types";

type MemoTransform = (memo: Memo) => Memo | undefined;

function adjustMemoPageTotalCount(page: MemoSearchPage, delta: number) {
  if (delta === 0) {
    return page;
  }

  return {
    ...page,
    totalCount: Math.max(page.totalCount + delta, 0),
  };
}

export function transformMemoArray(items: Memo[], transform: MemoTransform) {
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

export function transformMemoListData(
  data: InfiniteData<MemoSearchPage, unknown>,
  filters: MemoFilters,
  transform: MemoTransform,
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
    pages: nextPages.map((page) => adjustMemoPageTotalCount(page, -removedCount)),
  };
}

export function prependMemoListData(
  data: InfiniteData<MemoSearchPage, unknown>,
  filters: MemoFilters,
  memo: Memo,
) {
  if (!memoMatchesFilters(memo, filters) || data.pages.length === 0) {
    return data;
  }

  let removedExisting = false;

  const pagesWithoutMemo = data.pages.map((page) => {
    const nextItems = page.items.filter((item) => item.id !== memo.id);

    if (nextItems.length === page.items.length) {
      return page;
    }

    removedExisting = true;
    return {
      ...page,
      items: nextItems,
    };
  });

  const [firstPage, ...restPages] = pagesWithoutMemo;
  if (!firstPage) {
    return data;
  }

  const nextPages = [
    {
      ...firstPage,
      items: [memo, ...firstPage.items],
    },
    ...restPages,
  ];
  const totalDelta = removedExisting ? 0 : 1;

  return {
    ...data,
    pages: nextPages.map((page) => adjustMemoPageTotalCount(page, totalDelta)),
  };
}
