"use client";

import { useCallback } from "react";
import type { Editor } from "@tiptap/core";

interface UseEditorInstanceCallbacksOptions {
  setExpanded: (expanded: boolean) => void;
  setHasFocus: (hasFocus: boolean) => void;
  syncEmptyState: (isEmpty: boolean) => void;
  syncMarkdownState: (markdown: string) => void;
}

function syncEditorContent(
  editor: Editor,
  syncEmptyState: (isEmpty: boolean) => void,
  syncMarkdownState: (markdown: string) => void,
) {
  syncEmptyState(editor.isEmpty);
  syncMarkdownState(editor.isEmpty ? "" : editor.getMarkdown());
}

export function useEditorInstanceCallbacks({
  setExpanded,
  setHasFocus,
  syncEmptyState,
  syncMarkdownState,
}: UseEditorInstanceCallbacksOptions) {
  const handleFocus = useCallback(() => {
    setHasFocus(true);
    setExpanded(true);
  }, [setExpanded, setHasFocus]);

  const handleBlur = useCallback(() => {
    setHasFocus(false);
  }, [setHasFocus]);

  const handleCreate = useCallback(({ editor }: { editor: Editor }) => {
    syncEditorContent(editor, syncEmptyState, syncMarkdownState);
  }, [syncEmptyState, syncMarkdownState]);

  const handleUpdate = useCallback(({ editor }: { editor: Editor }) => {
    syncEditorContent(editor, syncEmptyState, syncMarkdownState);
  }, [syncEmptyState, syncMarkdownState]);

  return {
    handleBlur,
    handleCreate,
    handleFocus,
    handleUpdate,
  };
}
