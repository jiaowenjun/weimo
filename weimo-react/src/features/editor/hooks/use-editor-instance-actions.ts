"use client";

import { useCallback } from "react";
import type { Editor } from "@tiptap/core";

interface UseEditorInstanceActionsOptions {
  editor: Editor | null;
  onSave: (markdown: string) => void;
  saving: boolean;
  syncEmptyState: (isEmpty: boolean) => void;
  syncMarkdownState: (markdown: string) => void;
}

export function useEditorInstanceActions({
  editor,
  onSave,
  saving,
  syncEmptyState,
  syncMarkdownState,
}: UseEditorInstanceActionsOptions) {
  const handleSaveClick = useCallback(() => {
    if (!editor || saving) {
      return;
    }

    onSave(editor.getMarkdown());
  }, [editor, onSave, saving]);

  const clear = useCallback(() => {
    if (!editor) {
      return;
    }

    editor.commands.clearContent();
    syncEmptyState(true);
    syncMarkdownState("");
  }, [editor, syncEmptyState, syncMarkdownState]);

  const focus = useCallback(() => {
    editor?.commands.focus();
  }, [editor]);

  const getMarkdown = useCallback(() => editor?.getMarkdown() ?? "", [editor]);

  return {
    clear,
    focus,
    getMarkdown,
    handleSaveClick,
  };
}
