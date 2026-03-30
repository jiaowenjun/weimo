import type { ReactNode } from "react";
import type { Extension, Editor as TiptapEditor } from "@tiptap/core";

import type { TagTree } from "@/features/workspace/model/workspace.types";
import type {
  TagCompletionSession,
  TagCompletionSuggestion,
} from "@/features/editor/lib/tag-completion";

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

export type TagCompletionPopupPosition = {
  top: number;
  left: number;
  maxWidth: number;
};

export type EditorTagCompletionState = {
  key: string;
  session: TagCompletionSession;
  currentLine: string;
  lineFrom: number;
  lineTo: number;
  selected: number;
};

export interface MarkdownEditorProps {
  initialContent?: string;
  tagTree?: TagTree;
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
  scrollVariant?: "composer-inline" | "composer-dialog" | "editor" | "editor-embedded";
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  saveLabel?: string;
  extensions?: Extension[];
  /** Rendered after the editor viewport (and completion) and before the bottom toolbar. */
  footerSlotBeforeControls?: ReactNode;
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
  completion: EditorTagCompletionState | null;
  completionPopup: TagCompletionPopupPosition | null;
  completionWindowStart: number;
  visibleSuggestions: TagCompletionSuggestion[];
  toolbarState: {
    bold: boolean;
    italic: boolean;
    code: boolean;
  } | null;
  handleSaveClick: () => void;
  updateCompletionSelection: (index: number) => void;
  acceptSelectedCompletion: (index?: number) => boolean;
  completionItemLabel: (item: TagCompletionSuggestion) => string;
  setExpanded: (expanded: boolean) => void;
  clear: () => void;
  focus: () => void;
  getMarkdown: () => string;
}
