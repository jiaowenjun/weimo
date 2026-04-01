"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { Extension } from "@tiptap/core";
import { useEditor, useEditorState } from "@tiptap/react";

import { useEditorChangeReporting } from "@/features/editor/hooks/use-editor-change-reporting";
import { useEditorInteractionStore } from "@/features/editor/hooks/use-editor-interaction-store";
import { createEditorExtensions } from "@/features/editor/extensions/create-extensions";
import {
  editorViewportHeightClass,
  resolveInitialEditorContent,
  resolveScrollVariant,
} from "@/features/editor/lib/editor-presentation";
import type {
  MarkdownEditorProps,
  UseWeimoEditorResult,
} from "@/features/editor/model/editor.types";

export function useWeimoEditor({
  initialContent = "",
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
  const { hasInitialContent, initialEditorContent } = resolveInitialEditorContent(initialContent);
  const [hasFocus, setHasFocus] = useState(autoFocus);
  const [internalExpanded, setInternalExpanded] = useState(autoFocus);
  const [isEmpty, setIsEmpty] = useState(!hasInitialContent);
  const editorRootRef = useRef<HTMLDivElement>(null);
  const editorViewportRef = useRef<HTMLDivElement>(null);
  const getInteraction = useEditorInteractionStore({
    saving,
    onSave,
    onCancel,
  });
  const { syncEmptyState, syncMarkdownState } = useEditorChangeReporting({
    onEmptyChange,
    onMarkdownChange,
    setIsEmpty,
  });

  const isComposer = mode === "composer";
  const isExpanded = mode === "editor" ? true : (expanded ?? internalExpanded);
  const showControls = mode === "editor" || isExpanded || !isEmpty;
  const resolvedScrollVariant = resolveScrollVariant(mode, scrollVariant);
  const viewportHeightClass = editorViewportHeightClass(
    resolvedScrollVariant,
    showControls,
  );

  const setExpanded = useCallback((nextExpanded: boolean) => {
    onExpandedChange?.(nextExpanded);
    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }, [expanded, onExpandedChange]);

  const editor = useEditor({
    extensions: createEditorExtensions({
      placeholder,
      getInteraction,
      extraExtensions: extensions as Extension[],
    }),
    content: initialEditorContent,
    contentType: hasInitialContent ? "markdown" : undefined,
    immediatelyRender: false,
    editorProps: {
      attributes: {
        class:
          "tiptap min-w-0 text-base leading-7 text-foreground outline-none focus:outline-none",
      },
    },
    onFocus: () => {
      setHasFocus(true);
      setExpanded(true);
    },
    onBlur: () => {
      setHasFocus(false);
    },
    onCreate: ({ editor: created }) => {
      syncEmptyState(created.isEmpty);
      syncMarkdownState(created.isEmpty ? "" : created.getMarkdown());
    },
    onUpdate: ({ editor: current }) => {
      syncEmptyState(current.isEmpty);
      syncMarkdownState(current.isEmpty ? "" : current.getMarkdown());
    },
  });

  useEffect(() => {
    if (autoFocus && editor) {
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
    toolbarState,
    handleSaveClick,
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
