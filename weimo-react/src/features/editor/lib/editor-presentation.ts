import { type JSONContent } from "@tiptap/core";

import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";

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

export function resolveScrollVariant(
  mode: MarkdownEditorProps["mode"],
  scrollVariant?: MarkdownEditorProps["scrollVariant"],
) {
  if (scrollVariant) {
    return scrollVariant;
  }

  return mode === "composer" ? "composer-inline" : "editor";
}

export function editorViewportHeightClass(
  scrollVariant: NonNullable<MarkdownEditorProps["scrollVariant"]>,
  showControls: boolean,
) {
  if (scrollVariant === "composer-inline") {
    return showControls
      ? "min-h-[120px] max-h-[min(42dvh,22rem)]"
      : "min-h-[44px]";
  }

  if (scrollVariant === "composer-dialog") {
    return "min-h-[160px] max-h-[min(55dvh,30rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]";
  }

  if (scrollVariant === "editor-embedded") {
    return "max-h-[min(60dvh,34rem)]";
  }

  return "min-h-[220px] max-h-[min(60dvh,34rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]";
}
