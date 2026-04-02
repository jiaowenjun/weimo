"use client";

import { useEffect } from "react";
import type { Editor } from "@tiptap/core";

import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";

interface UseEditorAutoFocusOptions {
  autoFocus: boolean;
  autoFocusPosition: NonNullable<MarkdownEditorProps["autoFocusPosition"]>;
  editor: Editor | null;
}

export function useEditorAutoFocus({
  autoFocus,
  autoFocusPosition,
  editor,
}: UseEditorAutoFocusOptions) {
  useEffect(() => {
    if (autoFocus && editor) {
      editor.commands.focus(autoFocusPosition);
    }
  }, [autoFocus, autoFocusPosition, editor]);
}
