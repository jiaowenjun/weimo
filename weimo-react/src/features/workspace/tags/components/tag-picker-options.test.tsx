import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { TagPickerOptions } from "@/features/workspace/tags/components/tag-picker-options";

const { useTagTreeQueryMock } = vi.hoisted(() => ({
  useTagTreeQueryMock: vi.fn(),
}));

vi.mock("@/features/workspace/tags/query/use-tag-tree-query", () => ({
  useTagTreeQuery: () => useTagTreeQueryMock(),
}));

beforeEach(() => {
  useTagTreeQueryMock.mockReset();
});

afterEach(() => {
  cleanup();
});

describe("TagPickerOptions", () => {
  it("flattens the tag tree and disables excluded tags", () => {
    useTagTreeQueryMock.mockReturnValue({
      data: {
        label: "",
        tag: "",
        item_count: 2,
        children: [
          {
            label: "项目",
            tag: "项目",
            item_count: 1,
            children: [
              {
                label: "重构",
                tag: "项目/重构",
                item_count: 1,
                children: [],
              },
            ],
          },
        ],
      },
      isLoading: false,
    });

    render(
      <TagPickerOptions
        excludeTags={["项目/重构"]}
        onPickTag={() => undefined}
      />,
    );

    expect(screen.getByRole("button", { name: "项目" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "项目/重构" })).toBeDisabled();
  });

  it("shows the empty state when there is no data", () => {
    useTagTreeQueryMock.mockReturnValue({
      data: null,
      isLoading: false,
    });

    render(<TagPickerOptions onPickTag={() => undefined} />);

    expect(screen.getByText("暂无标签")).toBeInTheDocument();
  });
});
