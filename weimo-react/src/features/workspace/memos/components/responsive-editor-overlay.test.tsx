import type { ReactNode } from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ResponsiveEditorOverlay } from "@/features/workspace/memos/components/responsive-editor-overlay";
import { editorOverlaySurfacePreset } from "@/shared/ui/editor-surface-presets";

const surfaceCalls: Record<string, unknown>[] = [];

vi.mock("@/shared/ui/responsive-modal-surface", () => ({
  ResponsiveModalSurface: (props: Record<string, unknown> & { children: ReactNode }) => {
    surfaceCalls.push(props);
    return props.open ? <section>{props.children}</section> : null;
  },
}));

afterEach(() => {
  cleanup();
  surfaceCalls.length = 0;
});

describe("ResponsiveEditorOverlay", () => {
  it("uses the shared modal surface with the shared top bar", () => {
    const { getByTestId } = render(
      <ResponsiveEditorOverlay
        open
        onOpenChange={() => undefined}
        title="编辑笔记"
        description="描述"
        topBarAction={{
          ariaLabel: "保存修改",
          disabled: true,
          onAction: () => undefined,
        }}
        mobileContentClassName="mobile-panel"
        desktopContentClassName="desktop-panel"
      >
        <div>body</div>
      </ResponsiveEditorOverlay>,
    );

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      open: true,
      title: "编辑笔记",
      description: "描述",
      surfacePreset: editorOverlaySurfacePreset,
      topBarAction: {
        ariaLabel: "保存修改",
        disabled: true,
        onAction: expect.any(Function),
      },
    });
    expect(surfaceCalls[0].mobileContentClassName).toBe("mobile-panel");
    expect(surfaceCalls[0].desktopContentClassName).toBe("desktop-panel");
    expect(getByTestId("responsive-editor-overlay-body")).toHaveClass(
      "flex",
      "min-h-0",
      "flex-1",
      "flex-col",
    );
  });
});
