import type { PropsWithChildren } from "react";
import { act, renderHook } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useCreateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";
import type { Memo, MemoSearchPage } from "@/features/workspace/model/workspace.types";

const createMemo = vi.fn();

vi.mock("@/features/workspace/memos/api/memo.service", () => ({
  memoService: {
    create: (...args: unknown[]) => createMemo(...args),
    update: vi.fn(),
    remove: vi.fn(),
  },
}));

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

const existingMemo: Memo = {
  id: 2,
  content: "existing memo",
  tags: ["项目/重构"],
  createdAt: "2026-04-01T08:00:00.000Z",
  updatedAt: "2026-04-01T08:00:00.000Z",
};

describe("useCreateMemoMutation", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-04-03T08:00:00.000Z"));
    createMemo.mockReset();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("writes the created memo into matching caches without invalidating memo queries", async () => {
    const queryClient = createQueryClient();
    const invalidateQueries = vi.spyOn(queryClient, "invalidateQueries");

    queryClient.setQueryData(memoKeys.list({}, 20), {
      pages: [createMemoPage([existingMemo], 1)],
      pageParams: [null],
    });
    queryClient.setQueryData(memoKeys.list({ tag: "项目" }, 20), {
      pages: [createMemoPage([existingMemo], 1)],
      pageParams: [null],
    });
    queryClient.setQueryData(workspaceKeys.stats(), { note_count: 1 });
    queryClient.setQueryData(workspaceKeys.tagTree(), { tag: "root" });

    createMemo.mockResolvedValue(9);

    function Wrapper({ children }: PropsWithChildren) {
      return <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
    }

    const { result } = renderHook(() => useCreateMemoMutation(), {
      wrapper: Wrapper,
    });

    await act(async () => {
      await result.current.mutateAsync({
        content: "new memo",
        tags: ["项目/新建"],
      });
    });

    const createdMemo = queryClient.getQueryData<Memo>(memoKeys.detail(9));

    expect(createMemo).toHaveBeenCalledWith({
      content: "new memo",
      tags: ["项目/新建"],
    });
    expect(createdMemo).toMatchObject({
      id: 9,
      content: "new memo",
      tags: ["项目/新建"],
      createdAt: "2026-04-03T08:00:00.000Z",
      updatedAt: "2026-04-03T08:00:00.000Z",
    });
    expect(queryClient.getQueryData(memoKeys.list({}, 20))).toMatchObject({
      pages: [
        {
          items: [createdMemo, existingMemo],
          totalCount: 2,
        },
      ],
    });
    expect(queryClient.getQueryData(memoKeys.list({ tag: "项目" }, 20))).toMatchObject({
      pages: [
        {
          items: [createdMemo, existingMemo],
          totalCount: 2,
        },
      ],
    });
    expect(
      invalidateQueries.mock.calls.some(([options]) => options?.queryKey === memoKeys.all),
    ).toBe(false);
    expect(invalidateQueries).toHaveBeenCalledWith({
      queryKey: workspaceKeys.stats(),
    });
    expect(invalidateQueries).toHaveBeenCalledWith({
      queryKey: workspaceKeys.tagTree(),
    });
  });
});
