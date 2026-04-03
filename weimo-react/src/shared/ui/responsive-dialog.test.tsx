import type { ReactNode } from "react";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";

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

describe("ResponsiveDialog", () => {
  it("forwards dialog props to the shared modal surface", () => {
    render(
      <ResponsiveDialog
        open
        onOpenChange={() => undefined}
        title="标题"
        description="描述"
        mobileMaxHeight={320}
        mobileContentClassName="gap-2"
      desktopContentClassName="desktop-panel"
      hideDesktopCloseButton
      titleClassName="title-class"
      descriptionClassName="description-class"
      topBarAction={{
        ariaLabel: "确认",
        onAction: () => undefined,
      }}
      >
        <div>body</div>
      </ResponsiveDialog>,
    );

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      open: true,
      title: "标题",
      description: "描述",
      mobileMaxHeight: 320,
      mobileContentClassName: "gap-2",
      desktopContentClassName: "desktop-panel",
      hideDesktopCloseButton: true,
      titleClassName: "title-class",
      descriptionClassName: "description-class",
      topBarAction: expect.objectContaining({
        ariaLabel: "确认",
      }),
    });
  });
});
