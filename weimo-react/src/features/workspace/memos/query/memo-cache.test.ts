import { QueryClient } from "@tanstack/react-query";
import { describe, expect, it } from "vitest";

import {
  insertMemoCacheEntry,
  memoMatchesFilters,
  removeMemoCacheEntry,
  renameMemoTagInCache,
  syncMemoCacheEntry,
} from "@/features/workspace/memos/query/memo-cache";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import type { Memo, MemoSearchPage } from "@/features/workspace/model/workspace.types";

function createMemoPage(items: Memo[], totalCount = items.length): MemoSearchPage {
  return {
    items,
    nextCursor: null,
    hasMore: false,
    totalCount,
  };
}

function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
      },
    },
  });
}

const memoOne: Memo = {
  id: 1,
  content: "alpha memo",
  tags: ["项目/重构"],
  createdAt: "2026-04-01T08:00:00.000Z",
  updatedAt: "2026-04-01T08:00:00.000Z",
};

const memoTwo: Memo = {
  id: 2,
  content: "beta memo",
  tags: ["团队/同步"],
  createdAt: "2026-04-02T08:00:00.000Z",
  updatedAt: "2026-04-02T08:00:00.000Z",
};

describe("memo cache helpers", () => {
  it("prepends created memos into matching lists and syncs detail cache", () => {
    const queryClient = createQueryClient();
    const createdMemo: Memo = {
      id: 3,
      content: "gamma memo",
      tags: ["项目/新建"],
      createdAt: "2026-04-03T08:00:00.000Z",
      updatedAt: "2026-04-03T08:00:00.000Z",
    };

    queryClient.setQueryData(
      memoKeys.list({}, 20),
      {
        pages: [
          createMemoPage([memoOne], 2),
          createMemoPage([memoTwo], 2),
        ],
        pageParams: [null, "cursor-2"],
      },
    );
    queryClient.setQueryData(
      memoKeys.list({ tag: "项目" }, 20),
      {
        pages: [createMemoPage([memoOne], 1)],
        pageParams: [null],
      },
    );
    queryClient.setQueryData(
      memoKeys.list({ tag: "团队" }, 20),
      {
        pages: [createMemoPage([memoTwo], 1)],
        pageParams: [null],
      },
    );

    insertMemoCacheEntry(queryClient, createdMemo);

    expect(queryClient.getQueryData(memoKeys.detail(createdMemo.id))).toEqual(createdMemo);
    expect(queryClient.getQueryData(memoKeys.list({}, 20))).toMatchObject({
      pages: [
        {
          items: [createdMemo, memoOne],
          totalCount: 3,
        },
        {
          items: [memoTwo],
          totalCount: 3,
        },
      ],
    });
    expect(queryClient.getQueryData(memoKeys.list({ tag: "项目" }, 20))).toMatchObject({
      pages: [
        {
          items: [createdMemo, memoOne],
          totalCount: 2,
        },
      ],
    });
    expect(queryClient.getQueryData(memoKeys.list({ tag: "团队" }, 20))).toMatchObject({
      pages: [
        {
          items: [memoTwo],
          totalCount: 1,
        },
      ],
    });
  });

  it("updates detail, batch, and list caches while dropping entries that no longer match filters", () => {
    const queryClient = createQueryClient();
    const nextMemo = {
      ...memoOne,
      content: "alpha updated",
      tags: ["归档/重构"],
    };

    queryClient.setQueryData(memoKeys.detail(memoOne.id), memoOne);
    queryClient.setQueryData(memoKeys.batch([memoOne.id, memoTwo.id]), [memoOne, memoTwo]);
    queryClient.setQueryData(
      memoKeys.list({}, 20),
      {
        pages: [createMemoPage([memoOne, memoTwo])],
        pageParams: [null],
      },
    );
    queryClient.setQueryData(
      memoKeys.list({ tag: "项目" }, 20),
      {
        pages: [createMemoPage([memoOne])],
        pageParams: [null],
      },
    );

    syncMemoCacheEntry(queryClient, nextMemo);

    expect(queryClient.getQueryData(memoKeys.detail(memoOne.id))).toEqual(nextMemo);
    expect(queryClient.getQueryData(memoKeys.batch([memoOne.id, memoTwo.id]))).toEqual([
      nextMemo,
      memoTwo,
    ]);
    expect(queryClient.getQueryData(memoKeys.list({}, 20))).toMatchObject({
      pages: [
        {
          items: [nextMemo, memoTwo],
          totalCount: 2,
        },
      ],
    });
    expect(queryClient.getQueryData(memoKeys.list({ tag: "项目" }, 20))).toMatchObject({
      pages: [
        {
          items: [],
          totalCount: 0,
        },
      ],
    });
  });

  it("removes the deleted memo from detail, batch, and list caches", () => {
    const queryClient = createQueryClient();

    queryClient.setQueryData(memoKeys.detail(memoOne.id), memoOne);
    queryClient.setQueryData(memoKeys.batch([memoOne.id, memoTwo.id]), [memoOne, memoTwo]);
    queryClient.setQueryData(
      memoKeys.list({}, 20),
      {
        pages: [createMemoPage([memoOne, memoTwo])],
        pageParams: [null],
      },
    );

    removeMemoCacheEntry(queryClient, memoOne.id);

    expect(queryClient.getQueryData(memoKeys.detail(memoOne.id))).toBeUndefined();
    expect(queryClient.getQueryData(memoKeys.batch([memoOne.id, memoTwo.id]))).toEqual([memoTwo]);
    expect(queryClient.getQueryData(memoKeys.list({}, 20))).toMatchObject({
      pages: [
        {
          items: [memoTwo],
          totalCount: 1,
        },
      ],
    });
  });

  it("remaps renamed tags across cached memos", () => {
    const queryClient = createQueryClient();

    queryClient.setQueryData(memoKeys.detail(memoOne.id), memoOne);
    queryClient.setQueryData(
      memoKeys.list({}, 20),
      {
        pages: [createMemoPage([memoOne])],
        pageParams: [null],
      },
    );
    queryClient.setQueryData(
      memoKeys.list({ tag: "项目" }, 20),
      {
        pages: [createMemoPage([memoOne])],
        pageParams: [null],
      },
    );

    renameMemoTagInCache(queryClient, "项目", "归档");

    expect(queryClient.getQueryData(memoKeys.detail(memoOne.id))).toEqual({
      ...memoOne,
      tags: ["归档/重构"],
    });
    expect(queryClient.getQueryData(memoKeys.list({}, 20))).toMatchObject({
      pages: [
        {
          items: [
            {
              ...memoOne,
              tags: ["归档/重构"],
            },
          ],
        },
      ],
    });
    expect(queryClient.getQueryData(memoKeys.list({ tag: "项目" }, 20))).toMatchObject({
      pages: [
        {
          items: [],
          totalCount: 0,
        },
      ],
    });
  });

  it("matches parent tag filters against hierarchical tags", () => {
    expect(memoMatchesFilters(memoOne, { tag: "项目" })).toBe(true);
    expect(memoMatchesFilters(memoOne, { tag: "其他" })).toBe(false);
  });
});
