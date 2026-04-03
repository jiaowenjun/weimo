import type { ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";

const markdownEditorCalls: Record<string, unknown>[] = [];
const memoTagBarCalls: Record<string, unknown>[] = [];

vi.mock("@/features/editor/components/markdown-editor", () => ({
  MarkdownEditor: (props: Record<string, unknown> & { footerSlotBeforeControls?: unknown }) => {
    markdownEditorCalls.push(props);

    const footer =
      typeof props.footerSlotBeforeControls === "function"
        ? (
            props.footerSlotBeforeControls as (ctx: {
              editor: object;
              toolbarState: null;
            }) => ReactNode
          )({ editor: {}, toolbarState: null })
        : (props.footerSlotBeforeControls as ReactNode | undefined);

    return (
      <section data-testid="markdown-editor">
        <div data-testid="markdown-editor-mode">{String(props.mode)}</div>
        {footer}
      </section>
    );
  },
}));

vi.mock("@/features/workspace/memos/components/memo-tag-bar", () => ({
  MemoTagBar: (props: Record<string, unknown> & { tags: string[] }) => {
    memoTagBarCalls.push(props);
    return <div data-testid="memo-tag-bar">{props.tags.join(",")}</div>;
  },
}));

afterEach(() => {
  cleanup();
  markdownEditorCalls.length = 0;
  memoTagBarCalls.length = 0;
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
    expect(screen.getByRole("button", { name: "取消" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "保存修改" })).not.toBeInTheDocument();
    expect(markdownEditorCalls).toHaveLength(1);
    expect(memoTagBarCalls).toHaveLength(1);
    expect(markdownEditorCalls[0]).toMatchObject({
      mode: "editor",
      autoFocus: true,
      autoFocusPosition: "start",
      saveLabel: "保存修改",
      hideBottomActions: true,
    });
    expect(memoTagBarCalls[0]).toMatchObject({
      tags: ["工作"],
      editable: true,
      saving: false,
      saveAriaLabel: "保存修改",
    });
    expect(memoTagBarCalls[0].onSave).toEqual(expect.any(Function));
    expect(memoTagBarCalls[0].formatToolbar).toBeDefined();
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
    expect(screen.getByTestId("memo-tag-bar")).toBeInTheDocument();
    expect(markdownEditorCalls).toHaveLength(1);
    expect(memoTagBarCalls).toHaveLength(1);
    expect(markdownEditorCalls[0]).toMatchObject({
      mode: "composer",
      autoFocus: true,
      autoFocusPosition: "end",
      saveLabel: "发送",
      placeholder: "写点什么",
      hideBottomActions: true,
    });
    expect(memoTagBarCalls[0]).toMatchObject({
      tags: [],
      editable: true,
      saving: false,
      saveAriaLabel: "发送",
    });
    expect(memoTagBarCalls[0].onSave).toEqual(expect.any(Function));
    expect(memoTagBarCalls[0].formatToolbar).toBeDefined();
  });

  it("hides the footer save action when confirmation is handled outside the editor", () => {
    render(
      <MemoEditorSurface
        editorRef={{ current: null }}
        headerLabel="编辑笔记"
        initialContent="正文"
        tags={["工作"]}
        saving={false}
        showHeader={false}
        showFooterSaveButton={false}
        onSave={() => undefined}
        onCancel={() => undefined}
        onSaveFromEditor={() => undefined}
        onMarkdownChange={() => undefined}
        onTagClick={() => undefined}
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(screen.queryByText("编辑笔记")).not.toBeInTheDocument();
    expect(memoTagBarCalls).toHaveLength(1);
    expect(memoTagBarCalls[0]).toMatchObject({
      tags: ["工作"],
      editable: true,
      saving: false,
      saveAriaLabel: "保存修改",
    });
    expect(memoTagBarCalls[0].onSave).toBeUndefined();
    expect(memoTagBarCalls[0].formatToolbar).toBeDefined();
  });
});
