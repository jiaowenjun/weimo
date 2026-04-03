import type { CSSProperties, ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";

const mockUseKeyboardAvoidance = vi.fn();

vi.mock("@/shared/hooks/use-keyboard-avoidance", () => ({
  useKeyboardAvoidance: (...args: unknown[]) => mockUseKeyboardAvoidance(...args),
}));

vi.mock("@/shared/ui/sheet", () => ({
  Sheet: ({ children }: { children: ReactNode }) => <div data-testid="sheet-root">{children}</div>,
  SheetContent: ({
    children,
    className,
    style,
  }: {
    children: ReactNode;
    className?: string;
    style?: CSSProperties;
  }) => (
    <section
      data-testid="sheet-content"
      data-class-name={className}
      style={style}
    >
      {children}
    </section>
  ),
  SheetTitle: ({ children, className }: { children: ReactNode; className?: string }) => (
    <h1 className={className}>{children}</h1>
  ),
  SheetDescription: ({ children, className }: { children: ReactNode; className?: string }) => (
    <p className={className}>{children}</p>
  ),
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("ResponsiveBottomSheet", () => {
  it("renders the shared top bar and body chrome inside the sheet shell", () => {
    mockUseKeyboardAvoidance.mockReturnValue({
      availableHeight: null,
      keyboardInsetBottom: 0,
    });

    render(
      <ResponsiveBottomSheet
        open
        onOpenChange={() => undefined}
        title="标题"
        description="描述"
        maxHeight={320}
        topBarAction={{
          ariaLabel: "确认",
          onAction: () => undefined,
        }}
      >
        <div>body</div>
      </ResponsiveBottomSheet>,
    );

    expect(screen.getByTestId("sheet-content")).toHaveAttribute(
      "data-class-name",
      expect.stringContaining("pt-2"),
    );
    expect(screen.getByRole("button", { name: "关闭" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "确认" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "标题" })).toBeInTheDocument();
    expect(screen.getByText("描述")).toBeInTheDocument();
    expect(screen.getByText("body")).toBeInTheDocument();
  });
});
