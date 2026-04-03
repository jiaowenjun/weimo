import type { ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ResponsiveModalSurface } from "@/shared/ui/responsive-modal-surface";

const mockUseDeviceCapabilities = vi.fn();

vi.mock("@/shared/hooks/use-device-capabilities", () => ({
  useDeviceCapabilities: () => mockUseDeviceCapabilities(),
}));

vi.mock("@/shared/ui/dialog", () => ({
  Dialog: ({ children }: { children: ReactNode }) => <div data-testid="dialog-root">{children}</div>,
  DialogContent: ({
    children,
    className,
    hideCloseButton,
  }: {
    children: ReactNode;
    className?: string;
    hideCloseButton?: boolean;
  }) => (
    <section
      data-testid="dialog-content"
      data-class-name={className}
      data-hide-close-button={hideCloseButton ? "true" : "false"}
    >
      {children}
    </section>
  ),
  DialogTitle: ({
    children,
    className,
  }: {
    children: ReactNode;
    className?: string;
  }) => (
    <h1 className={className} data-testid="dialog-title">
      {children}
    </h1>
  ),
  DialogDescription: ({
    children,
    className,
  }: {
    children: ReactNode;
    className?: string;
  }) => (
    <p className={className} data-testid="dialog-description">
      {children}
    </p>
  ),
}));

vi.mock("@/shared/ui/responsive-sheet-content", () => ({
  ResponsiveBottomSheet: ({
    open,
    title,
    className,
    maxHeight,
    children,
  }: {
    open: boolean;
    title: string;
    className?: string;
    maxHeight?: number;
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

describe("ResponsiveModalSurface", () => {
  it("renders the desktop dialog shell with visible header by default", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

    render(
      <ResponsiveModalSurface
        open
        onOpenChange={() => undefined}
        title="标题"
        description="描述"
        desktopContentClassName="desktop-panel"
      >
        <div>body</div>
      </ResponsiveModalSurface>,
    );

    const content = screen.getByTestId("dialog-content");

    expect(content).toHaveAttribute("data-class-name", "desktop-panel");
    expect(content).toHaveAttribute("data-hide-close-button", "true");
    expect(screen.getByRole("button", { name: "关闭" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "标题" })).toBeInTheDocument();
    expect(screen.getByText("描述")).toBeInTheDocument();
    expect(screen.getByText("body")).toBeInTheDocument();
  });

  it("keeps accessibility titles while hiding the desktop header", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

    render(
      <ResponsiveModalSurface
        open
        onOpenChange={() => undefined}
        title="标题"
        description="描述"
        hideDesktopHeader
        hideDesktopCloseButton
      >
        <div>body</div>
      </ResponsiveModalSurface>,
    );

    expect(screen.getByTestId("dialog-title")).toHaveClass("sr-only");
    expect(screen.getByTestId("dialog-description")).toHaveClass("sr-only");
    expect(screen.getByTestId("dialog-content")).toHaveAttribute(
      "data-hide-close-button",
      "true",
    );
    expect(screen.queryByRole("button", { name: "关闭" })).not.toBeInTheDocument();
  });

  it("renders the mobile bottom sheet shell", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: true,
    });

    render(
      <ResponsiveModalSurface
        open
        onOpenChange={() => undefined}
        title="标题"
        description="描述"
        mobileContentClassName="gap-2"
        mobileMaxHeight={320}
      >
        <div>body</div>
      </ResponsiveModalSurface>,
    );

    const sheet = screen.getByTestId("responsive-bottom-sheet");

    expect(sheet).toHaveAttribute("data-class-name", "gap-2");
    expect(sheet).toHaveAttribute("data-max-height", "320");
    expect(sheet).toHaveAttribute("data-title", "标题");
    expect(screen.getByText("body")).toBeInTheDocument();
  });
});
