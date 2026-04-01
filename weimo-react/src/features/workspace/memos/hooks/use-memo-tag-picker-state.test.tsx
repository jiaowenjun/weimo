import { act, renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { useMemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";

describe("useMemoTagPickerState", () => {
  it("excludes current tags in add mode and resets after picking", () => {
    const onAddTag = vi.fn();
    const { result } = renderHook(() =>
      useMemoTagPickerState({
        tags: ["工作", "项目"],
        onAddTag,
      }),
    );

    act(() => {
      result.current.openPicker({ kind: "add" });
    });

    expect(result.current.pickerOpen).toBe(true);
    expect(result.current.excludeTags).toEqual(["工作", "项目"]);

    act(() => {
      result.current.setNewTagInput("新标签");
    });

    act(() => {
      result.current.handlePickTag("新标签");
    });

    expect(onAddTag).toHaveBeenCalledWith("新标签");
    expect(result.current.pickerOpen).toBe(false);
    expect(result.current.newTagInput).toBe("");
    expect(result.current.pickerMode).toBeNull();
  });

  it("excludes only the replaced tag target in replace mode", () => {
    const onReplaceTag = vi.fn();
    const { result } = renderHook(() =>
      useMemoTagPickerState({
        tags: ["工作", "项目"],
        onReplaceTag,
      }),
    );

    act(() => {
      result.current.openPicker({ kind: "replace", oldTag: "工作" });
    });

    expect(result.current.excludeTags).toEqual(["项目"]);

    act(() => {
      result.current.handlePickTag("生活");
    });

    expect(onReplaceTag).toHaveBeenCalledWith("工作", "生活");
  });

  it("clears draft input when closing the picker", () => {
    const { result } = renderHook(() =>
      useMemoTagPickerState({
        tags: ["工作"],
      }),
    );

    act(() => {
      result.current.openPicker({ kind: "add" });
      result.current.setNewTagInput("草稿");
    });

    act(() => {
      result.current.handlePickerOpenChange(false);
    });

    expect(result.current.pickerOpen).toBe(false);
    expect(result.current.newTagInput).toBe("");
    expect(result.current.pickerMode).toBeNull();
  });
});
