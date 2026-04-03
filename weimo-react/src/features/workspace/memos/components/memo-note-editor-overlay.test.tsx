import type { ReactNode } from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoNoteEditorOverlay } from "@/features/workspace/memos/components/memo-note-editor-overlay";
import {
  editorOverlaySurfacePreset,
  editorOverlaySurfacePresets,
} from "@/shared/ui/editor-surface-presets";

const overlayCalls: Record<string, unknown>[] = [];
const surfaceCalls: Record<string, unknown>[] = [];

vi.mock("@/features/workspace/memos/components/responsive-editor-overlay", () => ({
  ResponsiveEditorOverlay: (props: Record<string, unknown> & { children: ReactNode }) => {
    overlayCalls.push(props);
    return props.open ? <section>{props.children}</section> : null;
  },
}));

vi.mock("@/features/workspace/memos/components/memo-editor-surface", () => ({
  MemoEditorSurface: (props: Record<string, unknown>) => {
    surfaceCalls.push(props);
    return <div data-testid="memo-editor-surface" />;
  },
}));

afterEach(() => {
  cleanup();
  overlayCalls.length = 0;
  surfaceCalls.length = 0;
});

describe("MemoNoteEditorOverlay", () => {
  it("derives the create overlay configuration from the shared variant", () => {
    render(
      <MemoNoteEditorOverlay
        variant="create"
        open
        initialContent=""
        tags={["项目/重构"]}
        saving
        editorRef={{ current: null }}
        autoFocus={false}
        expanded
        onOpenChange={() => undefined}
        onSave={() => undefined}
        onCancel={() => undefined}
        onSaveFromEditor={() => undefined}
        onDraftChange={() => undefined}
        onExpandedChange={() => undefined}
        onTagClick={() => undefined}
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(overlayCalls).toHaveLength(1);
    expect(overlayCalls[0]).toMatchObject({
      open: true,
      title: "新建笔记",
      surfacePreset: editorOverlaySurfacePreset,
      topBarAction: {
        ariaLabel: "发送",
        disabled: true,
        onAction: expect.any(Function),
      },
    });

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      initialContent: "",
      tags: ["项目/重构"],
      saving: true,
      mode: "composer",
      scrollVariant: "composer-dialog",
      autoFocus: false,
      expanded: true,
      showHeader: false,
      showFooterSaveButton: false,
      saveLabel: "发送",
      saveAriaLabel: "发送",
      placeholder: "写点什么",
    });
    expect(surfaceCalls[0].className).toContain("min-h-0");
    expect(surfaceCalls[0].className).toContain("flex-1");
  });

  it("derives the edit overlay configuration from the shared variant", () => {
    render(
      <MemoNoteEditorOverlay
        variant="edit"
        open
        initialContent="正文"
        tags={["工作"]}
        saving={false}
        editorRef={{ current: null }}
        onOpenChange={() => undefined}
        onSave={() => undefined}
        onCancel={() => undefined}
        onSaveFromEditor={() => undefined}
        onDraftChange={() => undefined}
        onTagClick={() => undefined}
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(overlayCalls).toHaveLength(1);
    expect(overlayCalls[0]).toMatchObject({
      open: true,
      title: "编辑笔记",
      surfacePreset: editorOverlaySurfacePresets.compact,
      topBarAction: {
        ariaLabel: "保存修改",
        disabled: false,
        onAction: expect.any(Function),
      },
    });

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      initialContent: "正文",
      tags: ["工作"],
      saving: false,
      mode: "editor",
      showHeader: false,
      showFooterSaveButton: false,
      saveAriaLabel: "保存修改",
    });
    expect(surfaceCalls[0]).not.toHaveProperty("scrollVariant");
    expect(surfaceCalls[0].className).toContain("min-h-0");
    expect(surfaceCalls[0].className).toContain("flex-1");
  });
});
