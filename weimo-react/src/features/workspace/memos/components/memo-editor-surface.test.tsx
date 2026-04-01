import type { ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";

const markdownEditorCalls: Record<string, unknown>[] = [];

vi.mock("@/features/editor/components/markdown-editor", () => ({
  MarkdownEditor: (props: Record<string, unknown> & { footerSlotBeforeControls?: ReactNode }) => {
    markdownEditorCalls.push(props);

    return (
      <section data-testid="markdown-editor">
        <div data-testid="markdown-editor-mode">{String(props.mode)}</div>
        {props.footerSlotBeforeControls}
      </section>
    );
  },
}));

vi.mock("@/features/workspace/memos/components/memo-tag-bar", () => ({
  MemoTagBar: ({ tags }: { tags: string[] }) => (
    <div data-testid="memo-tag-bar">{tags.join(",")}</div>
  ),
}));

afterEach(() => {
  cleanup();
  markdownEditorCalls.length = 0;
});

describe("MemoEditorSurface", () => {
  it("renders the default edit shell and forwards editor props", () => {
    render(
      <MemoEditorSurface
        editorRef={{ current: null }}
        headerLabel="2026-04-01"
        initialContent="正文"
        tags={["工作"]}
        saving={false}
        onSave={() => undefined}
        onCancel={() => undefined}
        onSaveFromEditor={() => undefined}
        onMarkdownChange={() => undefined}
        onTagClick={() => undefined}
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(screen.getByText("2026-04-01")).toBeInTheDocument();
    expect(screen.getByTestId("memo-tag-bar")).toHaveTextContent("工作");
    expect(markdownEditorCalls).toHaveLength(1);
    expect(markdownEditorCalls[0]).toMatchObject({
      mode: "editor",
      autoFocus: true,
      autoFocusPosition: "start",
      saveLabel: "保存修改",
      hideBottomActions: true,
    });
  });

  it("supports composer-specific shell options", () => {
    render(
      <MemoEditorSurface
        editorRef={{ current: null }}
        headerLabel="新建笔记"
        initialContent=""
        tags={[]}
        saving={false}
        mode="composer"
        showHeader={false}
        showTagBar={false}
        onSave={() => undefined}
        onCancel={() => undefined}
        onSaveFromEditor={() => undefined}
        onMarkdownChange={() => undefined}
        onTagClick={() => undefined}
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(screen.queryByText("新建笔记")).not.toBeInTheDocument();
    expect(screen.queryByTestId("memo-tag-bar")).not.toBeInTheDocument();
    expect(markdownEditorCalls).toHaveLength(1);
    expect(markdownEditorCalls[0]).toMatchObject({
      mode: "composer",
      autoFocus: true,
      autoFocusPosition: "end",
      saveLabel: "发送",
      placeholder: "写点什么",
      hideBottomActions: true,
    });
  });
});
