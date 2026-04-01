"use client";

import { useCallback, useState } from "react";

import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";

interface UseEditorExpansionStateOptions {
  autoFocus?: boolean;
  expanded?: boolean;
  mode?: MarkdownEditorProps["mode"];
  isEmpty: boolean;
  onExpandedChange?: (expanded: boolean) => void;
}

export function useEditorExpansionState({
  autoFocus = false,
  expanded,
  mode = "editor",
  isEmpty,
  onExpandedChange,
}: UseEditorExpansionStateOptions) {
  const [internalExpanded, setInternalExpanded] = useState(autoFocus);

  const isComposer = mode === "composer";
  const isExpanded = mode === "editor" ? true : (expanded ?? internalExpanded);
  const showControls = mode === "editor" || isExpanded || !isEmpty;

  const setExpanded = useCallback((nextExpanded: boolean) => {
    onExpandedChange?.(nextExpanded);

    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }, [expanded, onExpandedChange]);

  return {
    isComposer,
    isExpanded,
    showControls,
    setExpanded,
  };
}
