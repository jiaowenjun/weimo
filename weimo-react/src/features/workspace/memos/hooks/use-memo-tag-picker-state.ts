"use client";

import { useMemo, useState } from "react";

import type { TagPickerViewMode } from "@/features/workspace/tags/components/tag-picker-tree";

export type MemoTagPickerMode =
  | { kind: "add" }
  | { kind: "replace"; oldTag: string };

interface UseMemoTagPickerStateProps {
  tags: string[];
  onAddTag?: (tag: string) => void;
  onReplaceTag?: (oldTag: string, newTag: string) => void;
}

export interface MemoTagPickerState {
  pickerOpen: boolean;
  pickerMode: MemoTagPickerMode | null;
  newTagInput: string;
  viewMode: TagPickerViewMode;
  excludeTags: string[];
  openPicker: (mode: MemoTagPickerMode) => void;
  closePicker: () => void;
  handlePickerOpenChange: (open: boolean) => void;
  handlePickTag: (tag: string) => void;
  setNewTagInput: (value: string) => void;
  setViewMode: (mode: TagPickerViewMode) => void;
}

export function useMemoTagPickerState({
  tags,
  onAddTag,
  onReplaceTag,
}: UseMemoTagPickerStateProps): MemoTagPickerState {
  const [pickerOpen, setPickerOpen] = useState(false);
  const [pickerMode, setPickerMode] = useState<MemoTagPickerMode | null>(null);
  const [newTagInput, setNewTagInput] = useState("");
  const [viewMode, setViewMode] = useState<TagPickerViewMode>("list");

  const excludeTags = useMemo(() => {
    if (!pickerMode) return [];
    if (pickerMode.kind === "add") return tags;
    return tags.filter((tag) => tag !== pickerMode.oldTag);
  }, [pickerMode, tags]);

  function closePicker() {
    setPickerOpen(false);
    setPickerMode(null);
    setNewTagInput("");
  }

  function openPicker(mode: MemoTagPickerMode) {
    setPickerMode(mode);
    setPickerOpen(true);
  }

  function handlePickerOpenChange(open: boolean) {
    if (!open) {
      closePicker();
      return;
    }

    setPickerOpen(true);
  }

  function handlePickTag(tag: string) {
    if (!pickerMode) return;

    if (pickerMode.kind === "add") {
      onAddTag?.(tag);
    } else {
      onReplaceTag?.(pickerMode.oldTag, tag);
    }

    closePicker();
  }

  return {
    pickerOpen,
    pickerMode,
    newTagInput,
    viewMode,
    excludeTags,
    openPicker,
    closePicker,
    handlePickerOpenChange,
    handlePickTag,
    setNewTagInput,
    setViewMode,
  };
}
