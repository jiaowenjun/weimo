"use client";

import { useEffect, useRef, useState } from "react";
import {
  type Editor as TiptapEditor,
  type JSONContent,
  Extension,
} from "@tiptap/core";
import { Mathematics } from "@tiptap/extension-mathematics";
import Placeholder from "@tiptap/extension-placeholder";
import { TextSelection } from "@tiptap/pm/state";
import { Table, TableCell, TableHeader, TableRow } from "@tiptap/extension-table";
import TaskItem from "@tiptap/extension-task-item";
import TaskList from "@tiptap/extension-task-list";
import { Markdown } from "@tiptap/markdown";
import { useEditor, useEditorState } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";

import { SaveKeymap } from "@/features/editor/extensions/save-keymap";
import type {
  EditorTagCompletionState,
  InteractionContext,
  MarkdownEditorProps,
  TagCompletionPopupPosition,
  UseWeimoEditorResult,
} from "@/features/editor/model/editor.types";
import type { TagTree } from "@/features/workspace/model/workspace.types";
import {
  acceptSpaceAfterTrailingSlash,
  acceptSuggestion,
  sessionForCursor,
  type AcceptedTagCompletion,
  type TagCompletionSession,
  type TagCompletionSuggestion,
} from "@/lib/tag-completion";

const MAX_VISIBLE_COMPLETION_ITEMS = 6;

const EMPTY_EDITOR_DOCUMENT = {
  type: "doc",
  content: [{ type: "paragraph" }],
} satisfies JSONContent;

function completionSessionKey(session: TagCompletionSession) {
  return [
    session.parentTag,
    session.currentPrefix,
    session.replaceStartCol,
    session.replaceEndCol,
    session.suggestions.map((item) => item.fullTag).join("\u0000"),
  ].join("|");
}

function countRows(input: string) {
  return input.split("\n").length - 1;
}

function buildTagCompletionState(
  editor: TiptapEditor,
  tagTree: TagTree,
): Omit<EditorTagCompletionState, "key" | "selected"> | null {
  const { doc, selection } = editor.state;
  if (!editor.isFocused || !selection.empty || !selection.$from.parent.isTextblock) {
    return null;
  }

  const fullText = doc.textBetween(0, doc.content.size, "\n", "\n");
  const textBeforeCursor = doc.textBetween(0, selection.from, "\n", "\n");
  if (countRows(textBeforeCursor) !== countRows(fullText)) {
    return null;
  }

  const parent = selection.$from.parent;
  const parentStart = selection.$from.start();
  const parentText = parent.textBetween(0, parent.content.size, undefined, "\n");
  const beforeCursorInParent = parent.textBetween(
    0,
    selection.$from.parentOffset,
    undefined,
    "\n",
  );
  const lineStartOffset = beforeCursorInParent.lastIndexOf("\n") + 1;
  const nextLineBreak = parentText.indexOf("\n", lineStartOffset);
  const lineEndOffset = nextLineBreak === -1 ? parentText.length : nextLineBreak;
  const currentLine = parentText.slice(lineStartOffset, lineEndOffset);
  const cursorCol = beforeCursorInParent.length - lineStartOffset;
  const session = sessionForCursor(tagTree, [currentLine], [0, cursorCol]);

  if (!session) {
    return null;
  }

  return {
    session,
    currentLine,
    lineFrom: parentStart + lineStartOffset,
    lineTo: parentStart + lineEndOffset,
  };
}

function buildTagCompletionPopupPosition(
  editor: TiptapEditor,
  root: HTMLDivElement,
  itemCount: number,
): TagCompletionPopupPosition | null {
  const { selection } = editor.state;
  if (!editor.isFocused || !selection.empty) {
    return null;
  }

  const rootRect = root.getBoundingClientRect();
  if (rootRect.width <= 0 || rootRect.height <= 0) {
    return null;
  }

  let cursorCoords: { left: number; top: number; bottom: number };
  try {
    cursorCoords = editor.view.coordsAtPos(selection.from);
  } catch {
    return null;
  }

  const estimatedHeight = Math.min(itemCount, MAX_VISIBLE_COMPLETION_ITEMS) * 40 + 22;
  const estimatedWidth = Math.min(320, Math.max(220, rootRect.width - 24));
  let left = cursorCoords.left - rootRect.left;
  let top = cursorCoords.bottom - rootRect.top + 10;

  if (left + estimatedWidth > rootRect.width - 8) {
    left = Math.max(8, rootRect.width - estimatedWidth - 8);
  } else {
    left = Math.max(8, left);
  }

  if (top + estimatedHeight > rootRect.height - 8) {
    top = Math.max(8, cursorCoords.top - rootRect.top - estimatedHeight - 10);
  }

  return {
    top,
    left,
    maxWidth: Math.max(160, rootRect.width - left - 8),
  };
}

function visibleCompletionWindow(total: number, selected: number) {
  if (total <= MAX_VISIBLE_COMPLETION_ITEMS) {
    return [0, total] as const;
  }

  const half = Math.floor(MAX_VISIBLE_COMPLETION_ITEMS / 2);
  let start = Math.max(0, selected - half);
  if (start + MAX_VISIBLE_COMPLETION_ITEMS > total) {
    start = total - MAX_VISIBLE_COMPLETION_ITEMS;
  }

  return [start, start + MAX_VISIBLE_COMPLETION_ITEMS] as const;
}

function hasShortcutModifiers(event: KeyboardEvent) {
  return event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
}

function resolveScrollVariant(
  mode: MarkdownEditorProps["mode"],
  scrollVariant?: MarkdownEditorProps["scrollVariant"],
) {
  if (scrollVariant) {
    return scrollVariant;
  }

  return mode === "composer" ? "composer-inline" : "editor";
}

function editorViewportHeightClass(
  scrollVariant: NonNullable<MarkdownEditorProps["scrollVariant"]>,
  showControls: boolean,
) {
  if (scrollVariant === "composer-inline") {
    return showControls
      ? "min-h-[120px] max-h-[min(42dvh,22rem)]"
      : "min-h-[44px]";
  }

  if (scrollVariant === "composer-dialog") {
    return "min-h-[160px] max-h-[min(55dvh,30rem)]";
  }

  return "min-h-[220px] max-h-[min(60dvh,34rem)]";
}

export function completionItemLabel(item: TagCompletionSuggestion) {
  return item.hasChildren ? `${item.label}/` : item.label;
}

export function useWeimoEditor({
  initialContent = "",
  tagTree,
  onSave,
  onCancel,
  onMarkdownChange,
  onEmptyChange,
  placeholder,
  autoFocus = false,
  autoFocusPosition = "end",
  saving = false,
  mode = "editor",
  scrollVariant,
  expanded,
  onExpandedChange,
  extensions = [],
}: MarkdownEditorProps): UseWeimoEditorResult {
  const hasInitialContent = initialContent.trim().length > 0;
  const initialEditorContent = hasInitialContent
    ? initialContent
    : EMPTY_EDITOR_DOCUMENT;
  const [hasFocus, setHasFocus] = useState(autoFocus);
  const [internalExpanded, setInternalExpanded] = useState(autoFocus);
  const [isEmpty, setIsEmpty] = useState(!hasInitialContent);
  const [completion, setCompletion] = useState<EditorTagCompletionState | null>(null);
  const [completionPopup, setCompletionPopup] =
    useState<TagCompletionPopupPosition | null>(null);
  const interactionRef = useRef<InteractionContext>({
    saving,
    onSave,
    onCancel,
  });
  const emptyChangeRef = useRef(onEmptyChange);
  const markdownChangeRef = useRef(onMarkdownChange);
  const reportedEmptyRef = useRef<boolean | null>(null);
  const reportedMarkdownRef = useRef<string | null>(null);
  const editorRootRef = useRef<HTMLDivElement>(null);
  const editorViewportRef = useRef<HTMLDivElement>(null);
  const editorRef = useRef<TiptapEditor | null>(null);
  const tagTreeRef = useRef<TagTree | null>(null);
  const completionRef = useRef<EditorTagCompletionState | null>(null);
  const completionFrameRef = useRef<number | null>(null);

  const isComposer = mode === "composer";
  const isExpanded = mode === "editor" ? true : (expanded ?? internalExpanded);
  const showControls = mode === "editor" || isExpanded || !isEmpty;
  const resolvedScrollVariant = resolveScrollVariant(mode, scrollVariant);
  const viewportHeightClass = editorViewportHeightClass(
    resolvedScrollVariant,
    showControls,
  );

  function clearCompletion() {
    completionRef.current = null;
    setCompletion(null);
    setCompletionPopup(null);
  }

  function dismissCompletion() {
    if (!completionRef.current) {
      return false;
    }

    clearCompletion();
    return true;
  }

  function setExpanded(nextExpanded: boolean) {
    onExpandedChange?.(nextExpanded);
    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }

  interactionRef.current = { saving, onSave, onCancel, onEscape: dismissCompletion };
  emptyChangeRef.current = onEmptyChange;
  markdownChangeRef.current = onMarkdownChange;
  tagTreeRef.current = tagTree ?? null;

  function updateCompletionState(
    updater: (
      current: EditorTagCompletionState | null,
    ) => EditorTagCompletionState | null,
  ) {
    setCompletion((current) => {
      const next = updater(current);
      completionRef.current = next;
      return next;
    });
  }

  function syncCompletionPopupPosition() {
    const currentEditor = editorRef.current;
    const currentCompletion = completionRef.current;
    const root = editorRootRef.current;

    if (!currentEditor || !currentCompletion || !root) {
      setCompletionPopup(null);
      return;
    }

    const nextPopup = buildTagCompletionPopupPosition(
      currentEditor,
      root,
      currentCompletion.session.suggestions.length,
    );

    setCompletionPopup((current) => {
      if (!nextPopup) {
        return null;
      }

      if (
        current &&
        current.top === nextPopup.top &&
        current.left === nextPopup.left &&
        current.maxWidth === nextPopup.maxWidth
      ) {
        return current;
      }

      return nextPopup;
    });
  }

  function scheduleCompletionPopupPosition() {
    if (completionFrameRef.current !== null) {
      return;
    }

    completionFrameRef.current = window.requestAnimationFrame(() => {
      completionFrameRef.current = null;
      syncCompletionPopupPosition();
    });
  }

  function recomputeCompletion() {
    const currentEditor = editorRef.current;
    const currentTagTree = tagTreeRef.current;

    if (!currentEditor || !currentTagTree) {
      clearCompletion();
      return;
    }

    let shouldSyncPopup = false;

    updateCompletionState((current) => {
      const next = buildTagCompletionState(currentEditor, currentTagTree);
      if (!next) {
        return null;
      }

      shouldSyncPopup = true;
      const key = completionSessionKey(next.session);
      const selected =
        current?.key === key
          ? Math.min(current.selected, next.session.suggestions.length - 1)
          : 0;

      return {
        ...next,
        key,
        selected,
      };
    });

    if (shouldSyncPopup) {
      scheduleCompletionPopupPosition();
    } else {
      setCompletionPopup(null);
    }
  }

  function applyAcceptedCompletion(accepted: AcceptedTagCompletion) {
    const currentEditor = editorRef.current;
    const currentCompletion = completionRef.current;
    if (!currentEditor || !currentCompletion) {
      return false;
    }

    const nextCursorPos = currentCompletion.lineFrom + accepted.cursorCol;
    const transaction = currentEditor.state.tr.insertText(
      accepted.line,
      currentCompletion.lineFrom,
      currentCompletion.lineTo,
    );
    transaction.setSelection(TextSelection.create(transaction.doc, nextCursorPos));
    currentEditor.view.dispatch(transaction.scrollIntoView());
    currentEditor.view.focus();
    return true;
  }

  function acceptSelectedCompletion(index = completionRef.current?.selected ?? 0) {
    const currentCompletion = completionRef.current;
    if (!currentCompletion) {
      return false;
    }

    const suggestion = currentCompletion.session.suggestions[index];
    if (!suggestion) {
      return false;
    }

    return applyAcceptedCompletion(
      acceptSuggestion(
        currentCompletion.currentLine,
        currentCompletion.session,
        suggestion,
      ),
    );
  }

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

  const editor = useEditor({
    extensions: [
      StarterKit,
      Markdown.configure({
        markedOptions: { gfm: true },
      }),
      Mathematics.configure({
        katexOptions: { throwOnError: false },
      }),
      Table.configure({
        resizable: false,
      }),
      TableRow,
      TableHeader,
      TableCell,
      TaskList,
      TaskItem.configure({
        nested: true,
      }),
      Placeholder.configure({
        placeholder: placeholder ?? "",
      }),
      SaveKeymap.configure({
        getInteraction: () => interactionRef.current,
      }),
      ...(extensions as Extension[]),
    ],
    content: initialEditorContent,
    contentType: hasInitialContent ? "markdown" : undefined,
    immediatelyRender: false,
    editorProps: {
      attributes: {
        class:
          "tiptap min-w-0 px-1 py-1 text-[15px] leading-7 text-foreground outline-none focus:outline-none",
      },
      handleKeyDown: (_view, event) => {
        if (event.isComposing || !completionRef.current) {
          return false;
        }

        if (event.key === "Tab" && !hasShortcutModifiers(event)) {
          event.preventDefault();
          updateCompletionState((current) => {
            if (!current) {
              return current;
            }

            return {
              ...current,
              selected: (current.selected + 1) % current.session.suggestions.length,
            };
          });
          return true;
        }

        if (event.key === "Enter" && !hasShortcutModifiers(event)) {
          event.preventDefault();
          return acceptSelectedCompletion();
        }

        if (event.key === " " && !hasShortcutModifiers(event)) {
          const currentCompletion = completionRef.current;
          if (!currentCompletion) {
            return false;
          }

          const accepted = acceptSpaceAfterTrailingSlash(
            currentCompletion.currentLine,
            currentCompletion.session,
          );
          if (!accepted) {
            return false;
          }

          event.preventDefault();
          return applyAcceptedCompletion(accepted);
        }

        return false;
      },
    },
    onFocus: () => {
      setHasFocus(true);
      setExpanded(true);
      recomputeCompletion();
    },
    onBlur: () => {
      setHasFocus(false);
      clearCompletion();
    },
    onCreate: ({ editor: created }) => {
      syncEmptyState(created.isEmpty);
      syncMarkdownState(created.isEmpty ? "" : created.getMarkdown());
      editorRef.current = created;
      recomputeCompletion();
    },
    onUpdate: ({ editor: current }) => {
      syncEmptyState(current.isEmpty);
      syncMarkdownState(current.isEmpty ? "" : current.getMarkdown());
      editorRef.current = current;
      recomputeCompletion();
    },
  });

  editorRef.current = editor;

  useEffect(() => {
    if (autoFocus && editor) {
      setExpanded(true);
      editor.commands.focus(autoFocusPosition);
    }
  }, [autoFocus, autoFocusPosition, editor]);

  useEffect(() => {
    recomputeCompletion();
  }, [editor, tagTree]);

  useEffect(() => {
    if (!editor) {
      clearCompletion();
      return;
    }

    const syncCompletion = () => {
      recomputeCompletion();
    };
    const clearEditorCompletion = () => {
      dismissCompletion();
    };

    editor.on("selectionUpdate", syncCompletion);
    editor.on("focus", syncCompletion);
    editor.on("blur", clearEditorCompletion);

    return () => {
      editor.off("selectionUpdate", syncCompletion);
      editor.off("focus", syncCompletion);
      editor.off("blur", clearEditorCompletion);
    };
  }, [editor]);

  useEffect(() => {
    if (!completion) {
      setCompletionPopup(null);
      return;
    }

    const syncPosition = () => {
      scheduleCompletionPopupPosition();
    };
    const viewport = editorViewportRef.current;

    scheduleCompletionPopupPosition();
    viewport?.addEventListener("scroll", syncPosition, { passive: true });
    window.addEventListener("resize", syncPosition);
    window.addEventListener("scroll", syncPosition, {
      capture: true,
      passive: true,
    });
    return () => {
      viewport?.removeEventListener("scroll", syncPosition);
      window.removeEventListener("resize", syncPosition);
      window.removeEventListener("scroll", syncPosition, true);
    };
  }, [completion]);

  useEffect(() => {
    return () => {
      if (completionFrameRef.current !== null) {
        window.cancelAnimationFrame(completionFrameRef.current);
      }
    };
  }, []);

  const toolbarState = useEditorState({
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

  function handleSaveClick() {
    if (!editor || saving) return;
    onSave(editor.getMarkdown());
  }

  const [completionWindowStart, completionWindowEnd] = completion
    ? visibleCompletionWindow(
        completion.session.suggestions.length,
        completion.selected,
      )
    : [0, 0];
  const visibleSuggestions = completion
    ? completion.session.suggestions.slice(
        completionWindowStart,
        completionWindowEnd,
      )
    : [];

  return {
    editor,
    editorRootRef,
    editorViewportRef,
    hasFocus,
    isComposer,
    isExpanded,
    showControls,
    viewportHeightClass,
    completion,
    completionPopup,
    completionWindowStart,
    visibleSuggestions,
    toolbarState,
    handleSaveClick,
    updateCompletionSelection: (index) => {
      updateCompletionState((current) =>
        current
          ? {
              ...current,
              selected: index,
            }
          : current,
      );
    },
    acceptSelectedCompletion,
    completionItemLabel,
    setExpanded,
    clear: () => {
      if (!editor) return;
      editor.commands.clearContent();
      syncEmptyState(true);
      syncMarkdownState("");
    },
    focus: () => {
      editor?.commands.focus();
    },
    getMarkdown: () => editor?.getMarkdown() ?? "",
  };
}
