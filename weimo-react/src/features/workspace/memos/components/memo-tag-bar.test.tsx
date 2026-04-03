import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";

vi.mock("@/shared/hooks/use-device-capabilities", () => ({
  useDeviceCapabilities: () => ({
    prefersTouchSurface: false,
  }),
}));

vi.mock("@/features/workspace/memos/components/memo-tag-picker-content", () => ({
  MemoTagPickerContent: () => (
    <div>
      <p>选择标签</p>
      <input aria-label="新标签名称" />
    </div>
  ),
}));

vi.mock("@/shared/ui/responsive-anchored-surface", () => ({
  ResponsiveAnchoredSurface: ({
    anchor,
    open,
    children,
  }: {
    anchor: ReactNode;
    open: boolean;
    children: ReactNode;
  }) => (
    <div>
      {anchor}
      {open ? <section>{children}</section> : null}
    </div>
  ),
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("MemoTagBar", () => {
  it("renders a save action on the right in editable mode", () => {
    const onSave = vi.fn();

    render(
      <MemoTagBar
        tags={[]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
        onSave={onSave}
        saveAriaLabel="发送"
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "发送" }));

    expect(onSave).toHaveBeenCalledTimes(1);
  });

  it("opens the tag picker overlay when clicking add tag", () => {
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

  it("opens the tag picker overlay when replacing an existing tag", () => {
    render(
      <MemoTagBar
        tags={["工作"]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "#工作" }));

    expect(screen.getByText("选择标签")).toBeInTheDocument();
    expect(screen.getByLabelText("新标签名称")).toBeInTheDocument();
  });

  it("disables the save action while saving", () => {
    render(
      <MemoTagBar
        tags={["工作"]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
        onSave={() => undefined}
        saving
        saveAriaLabel="保存修改"
      />,
    );

    expect(screen.getByRole("button", { name: "保存修改" })).toBeDisabled();
  });

  it("delegates tag activation to onTagClick in read-only mode", () => {
    const onTagClick = vi.fn();

    render(<MemoTagBar tags={["工作"]} onTagClick={onTagClick} />);

    fireEvent.click(screen.getByRole("button", { name: "#工作" }));

    expect(onTagClick).toHaveBeenCalledWith("工作");
  });
});
