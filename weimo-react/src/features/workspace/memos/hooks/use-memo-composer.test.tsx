import { renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { useMemoComposer } from "@/features/workspace/memos/hooks/use-memo-composer";

const mutateAsync = vi.fn();
const setSelectedTag = vi.fn();
let selectedTag = "";

vi.mock("@/features/workspace/memos/query/use-memo-mutations", () => ({
  useCreateMemoMutation: () => ({
    isPending: false,
    mutateAsync,
  }),
}));

vi.mock("@/features/workspace/store/filter.store", () => ({
  useWorkspaceFilterStore: (
    selector: (
      state: {
        selectedTag: string;
        setSelectedTag: typeof setSelectedTag;
      },
    ) => unknown,
  ) => selector({ selectedTag, setSelectedTag }),
}));

describe("useMemoComposer", () => {
  beforeEach(() => {
    mutateAsync.mockReset();
    setSelectedTag.mockReset();
    selectedTag = "";
  });

  it("injects the current filter tag when the empty overlay session opens", async () => {
    selectedTag = "项目/重构";

    const { result, rerender } = renderHook(
      ({ draftMarkdown, overlayOpen }) =>
        useMemoComposer({
          draftMarkdown,
          overlayOpen,
        }),
      {
        initialProps: {
          draftMarkdown: "",
          overlayOpen: false,
        },
      },
    );

    expect(result.current.composerTags).toEqual([]);

    rerender({
      draftMarkdown: "",
      overlayOpen: true,
    });

    await waitFor(() => {
      expect(result.current.composerTags).toEqual(["项目/重构"]);
    });
  });

  it("does not inject the filter tag when the draft already has content", async () => {
    selectedTag = "项目/重构";

    const { result } = renderHook(() =>
      useMemoComposer({
        draftMarkdown: "已有草稿",
        overlayOpen: true,
      }),
    );

    await waitFor(() => {
      expect(result.current.composerTags).toEqual([]);
    });
  });

  it("stops reacting to filter changes while the overlay is closed", async () => {
    selectedTag = "项目/A";

    const { result, rerender } = renderHook(
      ({ draftMarkdown, overlayOpen }) =>
        useMemoComposer({
          draftMarkdown,
          overlayOpen,
        }),
      {
        initialProps: {
          draftMarkdown: "",
          overlayOpen: true,
        },
      },
    );

    await waitFor(() => {
      expect(result.current.composerTags).toEqual(["项目/A"]);
    });

    selectedTag = "项目/B";
    rerender({
      draftMarkdown: "",
      overlayOpen: false,
    });

    await waitFor(() => {
      expect(result.current.composerTags).toEqual(["项目/A"]);
    });

    rerender({
      draftMarkdown: "",
      overlayOpen: true,
    });

    await waitFor(() => {
      expect(result.current.composerTags).toEqual(["项目/A", "项目/B"]);
    });
  });
});
