import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";

const mockUseDeviceCapabilities = vi.fn();

vi.mock("@/shared/hooks/use-device-capabilities", () => ({
  useDeviceCapabilities: () => mockUseDeviceCapabilities(),
}));

vi.mock("@/features/workspace/memos/components/memo-tag-picker-content", () => ({
  MemoTagPickerContent: () => (
    <div>
      <p>选择标签</p>
      <input aria-label="新标签名称" />
    </div>
  ),
}));

vi.mock("@/shared/ui/responsive-sheet-content", () => ({
  ResponsiveBottomSheet: ({
    open,
    title,
    children,
  }: {
    open: boolean;
    title: string;
    children: ReactNode;
  }) =>
    open ? (
      <section>
        <h2>{title}</h2>
        {children}
      </section>
    ) : null,
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("MemoTagBar", () => {
  it("opens the desktop tag picker popover when clicking add tag", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      isWide: true,
      supportsHover: true,
      hasCoarsePointer: false,
      prefersTouchSurface: false,
      prefersDesktopSurface: true,
    });

    render(
      <MemoTagBar
        tags={[]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "添加标签" }));

    expect(screen.getByText("选择标签")).toBeInTheDocument();
    expect(screen.getByLabelText("新标签名称")).toBeInTheDocument();
  });

  it("opens the mobile tag picker sheet when clicking add tag", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      isWide: false,
      supportsHover: false,
      hasCoarsePointer: true,
      prefersTouchSurface: true,
      prefersDesktopSurface: false,
    });

    render(
      <MemoTagBar
        tags={[]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "添加标签" }));

    expect(screen.getByRole("heading", { name: "选择标签" })).toBeInTheDocument();
    expect(screen.getByLabelText("新标签名称")).toBeInTheDocument();
  });
});
