import type { ReactNode } from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoCardEditor } from "@/features/workspace/memos/components/memo-card-editor";
import { editorOverlaySurfacePresets } from "@/shared/ui/editor-surface-presets";

const overlayCalls: Record<string, unknown>[] = [];
const surfaceCalls: Record<string, unknown>[] = [];

interface MockResponsiveEditorOverlayProps {
  open: boolean;
  children: ReactNode;
}

vi.mock("@/features/workspace/memos/components/responsive-editor-overlay", () => ({
  ResponsiveEditorOverlay: (props: Record<string, unknown> & MockResponsiveEditorOverlayProps) => {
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

describe("MemoCardEditor", () => {
  it("routes card editing through ResponsiveEditorOverlay with shared editor presets", () => {
    const onSaveFromEditor = vi.fn();

    render(
      <MemoCardEditor
        open
        draft="正文"
        tags={["工作"]}
        saving
        editorRef={{ current: null }}
        onOpenChange={() => undefined}
        onSave={() => undefined}
        onCancel={() => undefined}
        onSaveFromEditor={onSaveFromEditor}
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
        disabled: true,
        onAction: expect.any(Function),
      },
    });

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      initialContent: "正文",
      tags: ["工作"],
      saving: true,
      saveAriaLabel: "保存修改",
      showHeader: false,
      showFooterSaveButton: false,
    });
    expect(surfaceCalls[0].className).toContain("min-h-0");
    expect(surfaceCalls[0].className).toContain("flex-1");

    (
      overlayCalls[0].topBarAction as {
        onAction: () => void;
      }
    ).onAction();

    expect(onSaveFromEditor).toHaveBeenCalledTimes(1);
  });
});
