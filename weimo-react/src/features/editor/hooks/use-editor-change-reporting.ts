"use client";

import { useEffect, useRef } from "react";

interface UseEditorChangeReportingOptions {
  onEmptyChange?: (isEmpty: boolean) => void;
  onMarkdownChange?: (markdown: string) => void;
  setIsEmpty: (isEmpty: boolean) => void;
}

export function useEditorChangeReporting({
  onEmptyChange,
  onMarkdownChange,
  setIsEmpty,
}: UseEditorChangeReportingOptions) {
  const emptyChangeRef = useRef(onEmptyChange);
  const markdownChangeRef = useRef(onMarkdownChange);
  const reportedEmptyRef = useRef<boolean | null>(null);
  const reportedMarkdownRef = useRef<string | null>(null);

  useEffect(() => {
    emptyChangeRef.current = onEmptyChange;
    markdownChangeRef.current = onMarkdownChange;
  }, [onEmptyChange, onMarkdownChange]);

  function syncEmptyState(nextIsEmpty: boolean) {
    setIsEmpty(nextIsEmpty);
    if (reportedEmptyRef.current === nextIsEmpty) {
      return;
    }

    reportedEmptyRef.current = nextIsEmpty;
    emptyChangeRef.current?.(nextIsEmpty);
  }

  function syncMarkdownState(nextMarkdown: string) {
    if (reportedMarkdownRef.current === nextMarkdown) {
      return;
    }

    reportedMarkdownRef.current = nextMarkdown;
    markdownChangeRef.current?.(nextMarkdown);
  }

  return {
    syncEmptyState,
    syncMarkdownState,
  };
}
