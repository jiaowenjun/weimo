import { type JSONContent } from "@tiptap/core";

import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";
import type { EditorViewportVariant } from "@/shared/ui/editor-surface-presets";

export const EMPTY_EDITOR_DOCUMENT = {
  type: "doc",
  content: [{ type: "paragraph" }],
} satisfies JSONContent;

export function resolveInitialEditorContent(initialContent: string) {
  const hasInitialContent = initialContent.trim().length > 0;

  return {
    hasInitialContent,
    initialEditorContent: hasInitialContent
      ? initialContent
      : EMPTY_EDITOR_DOCUMENT,
  };
}

export function resolveEditorViewportVariant(
  mode: MarkdownEditorProps["mode"],
  scrollVariant?: MarkdownEditorProps["scrollVariant"],
): EditorViewportVariant {
  if (scrollVariant) {
    return scrollVariant;
  }

  return mode === "composer" ? "composer-inline" : "editor";
}
