import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { SegmentedControl } from "@/shared/ui/segmented-control";

describe("SegmentedControl", () => {
  it("marks the active option and reports selection changes", () => {
    const onValueChange = vi.fn();

    render(
      <SegmentedControl
        value="month"
        options={[
          { value: "day", label: "按日" },
          { value: "month", label: "按月" },
          { value: "year", label: "按年" },
        ]}
        onValueChange={onValueChange}
        fullWidth
      />,
    );

    expect(screen.getByRole("button", { name: "按月" })).toHaveAttribute("aria-pressed", "true");

    fireEvent.click(screen.getByRole("button", { name: "按年" }));

    expect(onValueChange).toHaveBeenCalledWith("year");
  });
});
