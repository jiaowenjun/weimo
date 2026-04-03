"use client";

import type { ReactNode, RefObject } from "react";

import { EditorFormatToolbarButtons } from "@/features/editor/components/editor-format-toolbar-buttons";
import {
  MarkdownEditor,
  type MarkdownEditorHandle,
} from "@/features/editor/components/markdown-editor";
import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";
import { MemoEditorHeaderActions } from "@/features/workspace/memos/components/memo-editor-header-actions";
import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";

interface MemoEditorSurfaceProps {
  editorRef: RefObject<MarkdownEditorHandle | null>;
  headerLabel?: ReactNode;
  initialContent: string;
  tags: string[];
  saving: boolean;
  mode?: MarkdownEditorProps["mode"];
  scrollVariant?: MarkdownEditorProps["scrollVariant"];
  className?: string;
  autoFocus?: boolean;
  autoFocusPosition?: MarkdownEditorProps["autoFocusPosition"];
  expanded?: boolean;
  showHeader?: boolean;
  showFooterSaveButton?: boolean;
  saveLabel?: string;
  saveAriaLabel?: string;
  placeholder?: string;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
  onSaveFromEditor: () => void;
  onMarkdownChange?: (markdown: string) => void;
  onExpandedChange?: (expanded: boolean) => void;
  onEmptyChange?: (isEmpty: boolean) => void;
  onTagClick: (tag: string) => void;
  onAddTag: (tag: string) => void;
  onReplaceTag: (oldTag: string, newTag: string) => void;
}

export function MemoEditorSurface({
  editorRef,
  headerLabel,
  initialContent,
  tags,
  saving,
  mode = "editor",
  scrollVariant,
  className,
  autoFocus = true,
  autoFocusPosition,
  expanded,
  showHeader = true,
  showFooterSaveButton = true,
  saveLabel,
  saveAriaLabel,
  placeholder,
  onSave,
  onCancel,
  onSaveFromEditor,
  onMarkdownChange,
  onExpandedChange,
  onEmptyChange,
  onTagClick,
  onAddTag,
  onReplaceTag,
}: MemoEditorSurfaceProps) {
  const resolvedAutoFocusPosition =
    autoFocusPosition ?? (mode === "editor" ? "start" : "end");
  const resolvedSaveLabel = saveLabel ?? (mode === "composer" ? "发送" : "保存修改");
  const resolvedSaveAriaLabel =
    saveAriaLabel ?? (mode === "composer" ? "发送" : "保存修改");
  const resolvedPlaceholder = placeholder ?? (mode === "composer" ? "写点什么" : undefined);
  const shouldRenderHeader = showHeader && (headerLabel !== undefined || onCancel);

  return (
    <>
      {shouldRenderHeader ? (
        <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
          <span className="min-w-0 flex-1 truncate">{headerLabel}</span>
          <MemoEditorHeaderActions onCancel={onCancel} />
        </div>
      ) : null}
      <MarkdownEditor
        ref={editorRef}
        initialContent={initialContent}
        onSave={onSave}
        onCancel={onCancel}
        onMarkdownChange={onMarkdownChange}
        onEmptyChange={onEmptyChange}
        saving={saving}
        autoFocus={autoFocus}
        autoFocusPosition={resolvedAutoFocusPosition}
        mode={mode}
        scrollVariant={scrollVariant}
        expanded={expanded}
        onExpandedChange={onExpandedChange}
        saveLabel={resolvedSaveLabel}
        placeholder={resolvedPlaceholder}
        hideBottomActions
        className={className}
        footerSlotBeforeControls={({ editor, toolbarState }) => (
          <MemoTagBar
            tags={tags}
            onTagClick={onTagClick}
            editable
            onAddTag={onAddTag}
            onReplaceTag={onReplaceTag}
            formatToolbar={
              <EditorFormatToolbarButtons
                editor={editor}
                toolbarState={toolbarState}
                className="flex items-center gap-0.5"
              />
            }
            onSave={showFooterSaveButton ? onSaveFromEditor : undefined}
            saving={saving}
            saveAriaLabel={resolvedSaveAriaLabel}
          />
        )}
      />
    </>
  );
}
