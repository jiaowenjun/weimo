"use client";

import type { ReactNode } from "react";

import type { MemoTagPickerMode } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";

export function memoTagPickerTitleDisplay(mode: MemoTagPickerMode | null): ReactNode {
  if (!mode) return "选择标签";
  if (mode.kind === "add") return "添加新标签";
  return (
    <>
      修改标签{" "}
      <span className="italic">#{mode.oldTag}</span>
    </>
  );
}
