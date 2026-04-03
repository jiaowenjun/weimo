import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoComposerSection } from "@/features/workspace/memos/components/memo-composer";

const surfaceCalls: Record<string, unknown>[] = [];
const mutateAsync = vi.fn();
const setSelectedTag = vi.fn();

vi.mock("@/features/workspace/memos/components/memo-editor-surface", () => ({
  MemoEditorSurface: (props: Record<string, unknown>) => {
    surfaceCalls.push(props);
    return <section data-testid="memo-editor-surface" />;
  },
}));

vi.mock("@/features/workspace/memos/query/use-memo-mutations", () => ({
  useCreateMemoMutation: () => ({
    isPending: false,
    mutateAsync,
  }),
}));

vi.mock("@/features/workspace/store/filter.store", () => ({
  useWorkspaceFilterStore: (
    selector: (state: { setSelectedTag: typeof setSelectedTag; selectedTag: string }) => unknown,
  ) => selector({ setSelectedTag, selectedTag: "" }),
}));

afterEach(() => {
  cleanup();
  surfaceCalls.length = 0;
  mutateAsync.mockReset();
  setSelectedTag.mockReset();
});

describe("MemoComposerSection", () => {
  it("reuses MemoEditorSurface for the inline composer shell", () => {
    render(
      <MemoComposerSection
        autoFocus
        onCancel={() => undefined}
        onDraftChange={() => undefined}
      />,
    );

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      headerLabel: "新建笔记",
      mode: "composer",
      autoFocus: true,
      showHeader: true,
      showFooterSaveButton: true,
      saveLabel: "发送",
      saveAriaLabel: "发送",
      placeholder: "写点什么",
    });
    expect(surfaceCalls[0]).not.toHaveProperty("showTagBar");
    expect(surfaceCalls[0]).not.toHaveProperty("scrollVariant");
    expect(surfaceCalls[0].className).toBe("border-0 rounded-none bg-transparent px-0 py-0");
  });

  it("keeps the inline composer collapsed by default while reusing MemoEditorSurface", () => {
    render(
      <MemoComposerSection
        onCancel={() => undefined}
        onDraftChange={() => undefined}
      />,
    );

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      mode: "composer",
      showHeader: false,
      showFooterSaveButton: true,
    });
    expect(surfaceCalls[0]).not.toHaveProperty("showTagBar");
  });
});
