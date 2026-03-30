"use client";

import { useEffect, useRef, useState } from "react";
import { type JSONContent, Extension } from "@tiptap/core";
import { useEditor, useEditorState } from "@tiptap/react";

import { createEditorExtensions } from "@/features/editor/extensions/create-extensions";
import {
  useTagCompletion,
  completionItemLabel,
  type UseTagCompletionResult,
} from "@/features/editor/hooks/use-tag-completion";
import type {
  InteractionContext,
  MarkdownEditorProps,
  UseWeimoEditorResult,
} from "@/features/editor/model/editor.types";

const EMPTY_EDITOR_DOCUMENT = {
  type: "doc",
  content: [{ type: "paragraph" }],
} satisfies JSONContent;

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
    return "min-h-[160px] max-h-[min(55dvh,30rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]";
  }

  if (scrollVariant === "editor-embedded") {
    return "max-h-[min(60dvh,34rem)]";
  }

  return "min-h-[220px] max-h-[min(60dvh,34rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]";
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
  const completionActionsRef = useRef<Pick<
    UseTagCompletionResult,
    "handleCompletionKeyDown" | "recomputeCompletion" | "clearCompletion" | "dismissCompletion"
  > | null>(null);

  const isComposer = mode === "composer";
  const isExpanded = mode === "editor" ? true : (expanded ?? internalExpanded);
  const showControls = mode === "editor" || isExpanded || !isEmpty;
  const resolvedScrollVariant = resolveScrollVariant(mode, scrollVariant);
  const viewportHeightClass = editorViewportHeightClass(
    resolvedScrollVariant,
    showControls,
  );

  function setExpanded(nextExpanded: boolean) {
    onExpandedChange?.(nextExpanded);
    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }

  emptyChangeRef.current = onEmptyChange;
  markdownChangeRef.current = onMarkdownChange;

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
    extensions: createEditorExtensions({
      placeholder,
      getInteraction: () => interactionRef.current,
      extraExtensions: extensions as Extension[],
    }),
    content: initialEditorContent,
    contentType: hasInitialContent ? "markdown" : undefined,
    immediatelyRender: false,
    editorProps: {
      attributes: {
        class:
          "tiptap min-w-0 text-[15px] leading-7 text-foreground outline-none focus:outline-none",
      },
      handleKeyDown: (_view, event) => {
        return completionActionsRef.current?.handleCompletionKeyDown(event) ?? false;
      },
    },
    onFocus: () => {
      setHasFocus(true);
      setExpanded(true);
      completionActionsRef.current?.recomputeCompletion();
    },
    onBlur: () => {
      setHasFocus(false);
      completionActionsRef.current?.clearCompletion();
    },
    onCreate: ({ editor: created }) => {
      syncEmptyState(created.isEmpty);
      syncMarkdownState(created.isEmpty ? "" : created.getMarkdown());
      completionActionsRef.current?.recomputeCompletion();
    },
    onUpdate: ({ editor: current }) => {
      syncEmptyState(current.isEmpty);
      syncMarkdownState(current.isEmpty ? "" : current.getMarkdown());
      completionActionsRef.current?.recomputeCompletion();
    },
  });

  const tagCompletion = useTagCompletion({
    editor,
    tagTree: tagTree ?? null,
    editorRootRef,
    editorViewportRef,
  });

  interactionRef.current = {
    saving,
    onSave,
    onCancel,
    onEscape: tagCompletion.dismissCompletion,
  };

  completionActionsRef.current = tagCompletion;

  useEffect(() => {
    if (autoFocus && editor) {
      setExpanded(true);
      editor.commands.focus(autoFocusPosition);
    }
  }, [autoFocus, autoFocusPosition, editor]);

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

  return {
    editor,
    editorRootRef,
    editorViewportRef,
    hasFocus,
    isComposer,
    isExpanded,
    showControls,
    viewportHeightClass,
    completion: tagCompletion.completion,
    completionPopup: tagCompletion.completionPopup,
    completionWindowStart: tagCompletion.completionWindowStart,
    visibleSuggestions: tagCompletion.visibleSuggestions,
    toolbarState,
    handleSaveClick,
    updateCompletionSelection: tagCompletion.updateCompletionSelection,
    acceptSelectedCompletion: tagCompletion.acceptSelectedCompletion,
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
