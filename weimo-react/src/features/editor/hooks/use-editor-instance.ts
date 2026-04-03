"use client";

import { useRef, useState } from "react";
import { Extension } from "@tiptap/core";
import { useEditor } from "@tiptap/react";

import { useEditorAutoFocus } from "@/features/editor/hooks/use-editor-auto-focus";
import { useEditorChangeReporting } from "@/features/editor/hooks/use-editor-change-reporting";
import { useEditorExpansionState } from "@/features/editor/hooks/use-editor-expansion-state";
import { useEditorInstanceActions } from "@/features/editor/hooks/use-editor-instance-actions";
import { useEditorInstanceCallbacks } from "@/features/editor/hooks/use-editor-instance-callbacks";
import { useEditorInteractionStore } from "@/features/editor/hooks/use-editor-interaction-store";
import { useEditorToolbarState } from "@/features/editor/hooks/use-editor-toolbar-state";
import { createEditorExtensions } from "@/features/editor/extensions/create-extensions";
import {
  resolveEditorViewportVariant,
  resolveInitialEditorContent,
} from "@/features/editor/lib/editor-presentation";
import type {
  MarkdownEditorProps,
  UseWeimoEditorResult,
} from "@/features/editor/model/editor.types";
import { resolveEditorViewportHeightClass } from "@/shared/ui/editor-surface-presets";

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

  const { isComposer, isExpanded, showControls, setExpanded } = useEditorExpansionState({
    autoFocus,
    expanded,
    mode,
    isEmpty,
    onExpandedChange,
  });
  const {
    handleBlur,
    handleCreate,
    handleFocus,
    handleUpdate,
  } = useEditorInstanceCallbacks({
    setExpanded,
    setHasFocus,
    syncEmptyState,
    syncMarkdownState,
  });
  const viewportVariant = resolveEditorViewportVariant(mode, scrollVariant);
  const viewportHeightClass = resolveEditorViewportHeightClass(
    viewportVariant,
    showControls,
  );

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
    onFocus: handleFocus,
    onBlur: handleBlur,
    onCreate: handleCreate,
    onUpdate: handleUpdate,
  });

  useEditorAutoFocus({
    autoFocus,
    autoFocusPosition,
    editor,
  });

  const toolbarState = useEditorToolbarState(editor);
  const { clear, focus, getMarkdown, handleSaveClick } = useEditorInstanceActions({
    editor,
    onSave,
    saving,
    syncEmptyState,
    syncMarkdownState,
  });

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
    clear,
    focus,
    getMarkdown,
  };
}
