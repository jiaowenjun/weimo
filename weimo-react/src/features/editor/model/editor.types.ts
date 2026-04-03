import type { ReactNode } from "react";
import type { Extension, Editor as TiptapEditor } from "@tiptap/core";

import type { EditorViewportVariant } from "@/shared/ui/editor-surface-presets";

export type MarkdownEditorFooterSlotContext = {
  editor: TiptapEditor;
  toolbarState: {
    bold: boolean;
    italic: boolean;
    bulletList: boolean;
    orderedList: boolean;
    blockquote: boolean;
  } | null;
};

export interface MarkdownEditorHandle {
  getMarkdown: () => string;
  clear: () => void;
  focus: () => void;
}

export type InteractionContext = {
  saving: boolean;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
  onEscape?: () => boolean;
};

export interface MarkdownEditorProps {
  initialContent?: string;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
  onMarkdownChange?: (markdown: string) => void;
  onEmptyChange?: (isEmpty: boolean) => void;
  placeholder?: string;
  autoFocus?: boolean;
  autoFocusPosition?: "start" | "end";
  saving?: boolean;
  className?: string;
  mode?: "composer" | "editor";
  scrollVariant?: EditorViewportVariant;
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  saveLabel?: string;
  extensions?: Extension[];
  /** Rendered after the editor viewport (and completion) and before the bottom toolbar. */
  footerSlotBeforeControls?:
    | ReactNode
    | ((ctx: MarkdownEditorFooterSlotContext) => ReactNode);
  /** When true, bottom toolbar (cancel/save) is not rendered; parent can use ref + header actions. */
  hideBottomActions?: boolean;
}

export interface UseWeimoEditorResult {
  editor: TiptapEditor | null;
  editorRootRef: React.RefObject<HTMLDivElement | null>;
  editorViewportRef: React.RefObject<HTMLDivElement | null>;
  hasFocus: boolean;
  isComposer: boolean;
  isExpanded: boolean;
  showControls: boolean;
  viewportHeightClass: string;
  toolbarState: {
    bold: boolean;
    italic: boolean;
    bulletList: boolean;
    orderedList: boolean;
    blockquote: boolean;
  } | null;
  handleSaveClick: () => void;
  setExpanded: (expanded: boolean) => void;
  clear: () => void;
  focus: () => void;
  getMarkdown: () => string;
}
