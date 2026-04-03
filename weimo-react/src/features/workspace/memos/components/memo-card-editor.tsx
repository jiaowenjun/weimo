"use client";

import type { RefObject } from "react";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { ResponsiveEditorOverlay } from "@/features/workspace/memos/components/responsive-editor-overlay";
import { editorOverlaySurfacePreset } from "@/shared/ui/editor-surface-presets";

interface MemoCardEditorProps {
  open: boolean;
  draft: string;
  tags: string[];
  saving: boolean;
  editorRef: RefObject<MarkdownEditorHandle | null>;
  onOpenChange: (open: boolean) => void;
  onSave: (markdown: string) => void;
  onCancel: () => void;
  onSaveFromEditor: () => void;
  onDraftChange: (markdown: string) => void;
  onTagClick: (tag: string) => void;
  onAddTag: (tag: string) => void;
  onReplaceTag: (oldTag: string, newTag: string) => void;
}

function MemoCardEditorContent({
  editorRef,
  draft,
  tags,
  saving,
  onSave,
  onCancel,
  onSaveFromEditor,
  onDraftChange,
  onTagClick,
  onAddTag,
  onReplaceTag,
  className,
}: Omit<MemoCardEditorProps, "open" | "onOpenChange"> & {
  className: string;
}) {
  return (
    <MemoEditorSurface
      editorRef={editorRef}
      initialContent={draft}
      tags={tags}
      saving={saving}
      onSave={onSave}
      onCancel={onCancel}
      onSaveFromEditor={onSaveFromEditor}
      onMarkdownChange={onDraftChange}
      onTagClick={onTagClick}
      onAddTag={onAddTag}
      onReplaceTag={onReplaceTag}
      saveAriaLabel="保存修改"
      className={className}
      showHeader={false}
      showFooterSaveButton={false}
    />
  );
}

export function MemoCardEditor({
  open,
  draft,
  tags,
  saving,
  editorRef,
  onOpenChange,
  onSave,
  onCancel,
  onSaveFromEditor,
  onDraftChange,
  onTagClick,
  onAddTag,
  onReplaceTag,
}: MemoCardEditorProps) {
  return (
    <ResponsiveEditorOverlay
      open={open}
      onOpenChange={onOpenChange}
      title="编辑笔记"
      topBarAction={{
        ariaLabel: "保存修改",
        disabled: saving,
        onAction: onSaveFromEditor,
      }}
      desktopContentClassName={editorOverlaySurfacePreset.compactDesktopAdjustmentClassName}
    >
      <MemoCardEditorContent
        editorRef={editorRef}
        draft={draft}
        tags={tags}
        saving={saving}
        onSave={onSave}
        onCancel={onCancel}
        onSaveFromEditor={onSaveFromEditor}
        onDraftChange={onDraftChange}
        onTagClick={onTagClick}
        onAddTag={onAddTag}
        onReplaceTag={onReplaceTag}
        className="border-0 rounded-none bg-transparent px-0 py-0 min-h-0 flex-1"
      />
    </ResponsiveEditorOverlay>
  );
}
