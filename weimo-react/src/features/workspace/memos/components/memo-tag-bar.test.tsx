import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";

vi.mock("@/features/workspace/tags/components/tag-picker-dialog", () => ({
  TagPickerDialog: ({
    open,
    variant,
    targetTag,
  }: {
    open: boolean;
    variant: "add" | "replace" | "rename";
    targetTag?: string;
  }) => (
    open ? (
      <section>
        <p>
          {variant === "replace"
            ? `替换标签 #${targetTag}`
            : variant === "rename"
              ? `修改标签 #${targetTag}`
              : "添加新标签"}
        </p>
        <input aria-label={variant === "rename" ? "标签名称" : "新标签名称"} />
      </section>
    ) : null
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

  it("opens the tag picker dialog when clicking add tag", () => {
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

    expect(screen.getByText("添加新标签")).toBeInTheDocument();
    expect(screen.getByLabelText("新标签名称")).toBeInTheDocument();
  });

  it("shows add-tag label when there are no tags, icon-only when tags exist", () => {
    const { rerender } = render(
      <MemoTagBar
        tags={[]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "添加标签" })).toHaveTextContent(
      "标签",
    );

    rerender(
      <MemoTagBar
        tags={["工作"]}
        onTagClick={() => undefined}
        editable
        onAddTag={() => undefined}
        onReplaceTag={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "添加标签" })).not.toHaveTextContent(
      "标签",
    );
  });

  it("opens the tag picker dialog when replacing an existing tag", () => {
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

    expect(screen.getByText("替换标签 #工作")).toBeInTheDocument();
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
