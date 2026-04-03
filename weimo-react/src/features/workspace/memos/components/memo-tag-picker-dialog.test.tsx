import type { ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagPickerDialog } from "@/features/workspace/memos/components/memo-tag-picker-dialog";
import type { MemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";

const dialogCalls: Record<string, unknown>[] = [];

vi.mock("@/features/workspace/tags/components/tag-edit-dialog", () => ({
  TagEditDialog: (props: Record<string, unknown>) => {
    dialogCalls.push(props);
    return props.open ? <section aria-label={String(props.title)} /> : null;
  },
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  dialogCalls.length = 0;
});

function buildState(overrides: Partial<MemoTagPickerState> = {}): MemoTagPickerState {
  return {
    pickerOpen: true,
    pickerMode: { kind: "replace", oldTag: "工作" },
    newTagInput: "  新标签  ",
    excludeTags: ["生活"],
    openPicker: () => undefined,
    closePicker: () => undefined,
    handlePickerOpenChange: () => undefined,
    handlePickTag: () => undefined,
    setNewTagInput: () => undefined,
    ...overrides,
  };
}

describe("MemoTagPickerDialog", () => {
  it("keeps the anchor rendered while delegating dialog assembly to the shared tag edit dialog", () => {
    render(
      <MemoTagPickerDialog
        anchor={<button type="button">添加标签</button>}
        state={buildState()}
      />,
    );

    expect(screen.getByRole("button", { name: "添加标签" })).toBeInTheDocument();
    expect(dialogCalls).toHaveLength(1);
    expect(dialogCalls[0]).toMatchObject({
      open: true,
      title: "修改旧标签 #工作",
      draft: "  新标签  ",
      excludeTags: ["生活"],
      placeholder: "输入新标签",
      inputAriaLabel: "新标签名称",
      confirmAriaLabel: "确认添加标签",
      scrollRegionTestId: "memo-tag-picker-scroll-region",
    });
  });

  it("uses the add-mode title for new tags", () => {
    render(
      <MemoTagPickerDialog
        anchor={<button type="button">添加标签</button>}
        state={buildState({
          pickerMode: { kind: "add" },
        })}
      />,
    );

    expect(dialogCalls[0]).toMatchObject({
      title: "添加新标签",
    });
  });
});
