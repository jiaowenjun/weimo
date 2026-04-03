"use client";

import type { ReactNode, RefObject } from "react";

import {
  MarkdownEditor,
  type MarkdownEditorHandle,
} from "@/features/editor/components/markdown-editor";
import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";
import { MemoEditorHeaderActions } from "@/features/workspace/memos/components/memo-editor-header-actions";
import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";
import { ModalTopBar } from "@/shared/ui/modal-top-bar";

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
  headerVariant?: "inline" | "modal";
  showHeaderConfirmButton?: boolean;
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
  headerVariant = "inline",
  showHeaderConfirmButton = false,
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
  const shouldRenderHeader =
    showHeader && (headerLabel !== undefined || onCancel || showHeaderConfirmButton);

  return (
    <>
      {shouldRenderHeader ? (
        headerVariant === "modal" ? (
          <ModalTopBar
            className="mb-2"
            onClose={onCancel}
            action={
              showHeaderConfirmButton
                ? {
                    ariaLabel: resolvedSaveAriaLabel,
                    disabled: saving,
                    onAction: onSaveFromEditor,
                  }
                : undefined
            }
            title={
              headerLabel ? (
                <div className="truncate text-sm font-medium tracking-[-0.02em] text-foreground">
                  {headerLabel}
                </div>
              ) : null
            }
          />
        ) : (
          <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
            <span>{headerLabel}</span>
            <MemoEditorHeaderActions onCancel={onCancel} />
          </div>
        )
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
        footerSlotBeforeControls={
          <MemoTagBar
            tags={tags}
            onTagClick={onTagClick}
            editable
            onAddTag={onAddTag}
            onReplaceTag={onReplaceTag}
            onSave={showFooterSaveButton ? onSaveFromEditor : undefined}
            saving={saving}
            saveAriaLabel={resolvedSaveAriaLabel}
          />
        }
      />
    </>
  );
}
