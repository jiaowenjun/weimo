"use client";

import { useEditorState } from "@tiptap/react";
import type { Editor } from "@tiptap/core";

export function useEditorToolbarState(editor: Editor | null) {
  return useEditorState({
    editor,
    selector: ({ editor: current }) =>
      current
        ? {
            bold: current.isActive("bold"),
            italic: current.isActive("italic"),
            code: current.isActive("code"),
          }
        : null,
  });
}
