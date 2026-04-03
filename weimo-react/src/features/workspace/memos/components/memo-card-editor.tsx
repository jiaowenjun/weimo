"use client";

import type { RefObject } from "react";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { WORKSPACE_CARD_PADDING_CLASS } from "@/features/workspace/layout/workspace-layout-classes";
import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { ResponsiveEditorOverlay } from "@/features/workspace/memos/components/responsive-editor-overlay";
import { cn } from "@/infra/utils/cn";
import { editorOverlaySurfacePreset } from "@/shared/ui/responsive-surface-presets";

interface MemoCardEditorProps {
  embedded: boolean;
  open: boolean;
  timestamp: string;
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
  headerLabel,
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
  scrollVariant,
  showHeader = true,
  showFooterSaveButton = true,
}: Omit<MemoCardEditorProps, "embedded" | "open" | "onOpenChange" | "timestamp"> & {
  className: string;
  headerLabel?: string;
  showHeader?: boolean;
  showFooterSaveButton?: boolean;
  scrollVariant?: "editor-embedded";
}) {
  return (
    <MemoEditorSurface
      editorRef={editorRef}
      headerLabel={headerLabel}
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
      scrollVariant={scrollVariant}
      className={className}
      showHeader={showHeader}
      showFooterSaveButton={showFooterSaveButton}
    />
  );
}

export function MemoCardEditor({
  embedded,
  open,
  timestamp,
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
  if (embedded) {
    return (
      <article
        className={cn(
          "content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76",
          WORKSPACE_CARD_PADDING_CLASS,
        )}
      >
        <MemoCardEditorContent
          editorRef={editorRef}
          headerLabel={timestamp}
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
          scrollVariant="editor-embedded"
          className="mt-3 border-0 rounded-none bg-transparent px-0 py-0"
        />
      </article>
    );
  }

  return (
    <ResponsiveEditorOverlay
      open={open}
      onOpenChange={onOpenChange}
      title="编辑笔记"
      description="修改笔记正文与标签，完成后可保存。"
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
        showHeader={false}
        showFooterSaveButton={false}
        className="border-0 rounded-none bg-transparent px-0 py-0 min-h-0 flex-1"
      />
    </ResponsiveEditorOverlay>
  );
}
