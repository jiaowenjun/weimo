"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { Extension } from "@tiptap/core";
import { useEditor, useEditorState } from "@tiptap/react";

import { createEditorExtensions } from "@/features/editor/extensions/create-extensions";
import {
  editorViewportHeightClass,
  resolveInitialEditorContent,
  resolveScrollVariant,
} from "@/features/editor/lib/editor-presentation";
import type {
  InteractionContext,
  MarkdownEditorProps,
  UseWeimoEditorResult,
} from "@/features/editor/model/editor.types";

function createMutableValue<T>(initialValue: T) {
  let currentValue = initialValue;

  return {
    get: () => currentValue,
    set: (nextValue: T) => {
      currentValue = nextValue;
    },
  };
}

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

  const [interactionStore] = useState(() =>
    createMutableValue<InteractionContext>({
      saving,
      onSave,
      onCancel,
    }),
  );
  const emptyChangeRef = useRef(onEmptyChange);
  const markdownChangeRef = useRef(onMarkdownChange);
  const reportedEmptyRef = useRef<boolean | null>(null);
  const reportedMarkdownRef = useRef<string | null>(null);
  const editorRootRef = useRef<HTMLDivElement>(null);
  const editorViewportRef = useRef<HTMLDivElement>(null);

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

  useEffect(() => {
    interactionStore.set({
      saving,
      onSave,
      onCancel,
    });
  }, [interactionStore, onCancel, onSave, saving]);

  useEffect(() => {
    emptyChangeRef.current = onEmptyChange;
    markdownChangeRef.current = onMarkdownChange;
  }, [onEmptyChange, onMarkdownChange]);

  const getInteraction = interactionStore.get;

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
