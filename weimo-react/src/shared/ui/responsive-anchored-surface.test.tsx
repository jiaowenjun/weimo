import type { ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ResponsiveAnchoredSurface } from "@/shared/ui/responsive-anchored-surface";
import type { ResponsiveAnchoredSurfacePreset } from "@/shared/ui/surface-preset-types";

const mockUseDeviceCapabilities = vi.fn();

vi.mock("@/shared/hooks/use-device-capabilities", () => ({
  useDeviceCapabilities: () => mockUseDeviceCapabilities(),
}));

vi.mock("@/shared/ui/popover", () => ({
  Popover: ({ children }: { children: ReactNode }) => <div data-testid="popover-root">{children}</div>,
  PopoverAnchor: ({ children }: { children: ReactNode }) => (
    <div data-testid="popover-anchor">{children}</div>
  ),
  PopoverContent: ({
    children,
    className,
    align,
    side,
    kind,
  }: {
    children: ReactNode;
    className?: string;
    align?: string;
    side?: string;
    kind?: string;
  }) => (
    <section
      data-testid="popover-content"
      data-align={align}
      data-class-name={className}
      data-kind={kind}
      data-side={side}
    >
      {children}
    </section>
  ),
}));

vi.mock("@/shared/ui/responsive-sheet-content", () => ({
  ResponsiveBottomSheet: ({
    open,
    title,
    maxHeight,
    className,
    children,
  }: {
    open: boolean;
    title: string;
    maxHeight?: number;
    className?: string;
    children: ReactNode;
  }) =>
    open ? (
      <section
        data-testid="responsive-bottom-sheet"
        data-class-name={className}
        data-max-height={maxHeight}
        data-title={title}
      >
        {children}
      </section>
    ) : null,
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("ResponsiveAnchoredSurface", () => {
  it("renders a popover surface on desktop", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });
    const surfacePreset: ResponsiveAnchoredSurfacePreset = {
      desktopAlign: "start",
      desktopSide: "top",
      desktopKind: "form",
      desktopContentClassName: "preset-panel",
    };

    render(
      <ResponsiveAnchoredSurface
        anchor={<button type="button">anchor</button>}
        open
        onOpenChange={() => undefined}
        title="选择标签"
        surfacePreset={surfacePreset}
        desktopContentClassName="desktop-panel"
      >
        <div>picker-body</div>
      </ResponsiveAnchoredSurface>,
    );

    expect(screen.getByRole("button", { name: "anchor" })).toBeInTheDocument();

    const content = screen.getByTestId("popover-content");

    expect(content).toHaveAttribute("data-align", "start");
    expect(content).toHaveAttribute("data-class-name", "preset-panel desktop-panel");
    expect(content).toHaveAttribute("data-kind", "form");
    expect(content).toHaveAttribute("data-side", "top");
    expect(screen.getByText("picker-body")).toBeInTheDocument();
  });

  it("renders a bottom sheet on touch surfaces", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: true,
    });
    const surfacePreset: ResponsiveAnchoredSurfacePreset = {
      mobileMaxHeight: 320,
      mobileContentClassName: "preset-gap",
    };

    render(
      <ResponsiveAnchoredSurface
        anchor={<button type="button">anchor</button>}
        open
        onOpenChange={() => undefined}
        title="选择标签"
        surfacePreset={surfacePreset}
        mobileContentClassName="gap-2"
        mobileTopBarAction={{
          ariaLabel: "确认添加标签",
          onAction: () => undefined,
        }}
      >
        <div>picker-body</div>
      </ResponsiveAnchoredSurface>,
    );

    expect(screen.getByRole("button", { name: "anchor" })).toBeInTheDocument();

    const sheet = screen.getByTestId("responsive-bottom-sheet");

    expect(sheet).toHaveAttribute("data-class-name", "preset-gap gap-2");
    expect(sheet).toHaveAttribute("data-max-height", "320");
    expect(sheet).toHaveAttribute("data-title", "选择标签");
    expect(screen.getByText("picker-body")).toBeInTheDocument();
  });
});
