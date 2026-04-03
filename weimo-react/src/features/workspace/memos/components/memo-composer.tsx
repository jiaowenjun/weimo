"use client";

import type { RefObject } from "react";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import {
  WORKSPACE_CARD_PADDING_CLASS,
  WORKSPACE_INLINE_SECTION_PADDING_CLASS,
} from "@/features/workspace/layout/workspace-layout-classes";
import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { useMemoComposer } from "@/features/workspace/memos/hooks/use-memo-composer";
import { cn } from "@/infra/utils/cn";

interface MemoComposerSectionProps {
  presentation?: "inline" | "dialog";
  initialContent?: string;
  autoFocus?: boolean;
  expanded?: boolean;
  /** 与弹层 `open` 一致时，空草稿下会把当前筛选标签写入标签栏。 */
  overlayOpen?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  onCancel?: () => void;
  onEmptyChange?: (isEmpty: boolean) => void;
  onSaveSuccess?: () => void;
  onDraftChange?: (markdown: string) => void;
}

interface MemoComposerSurfaceProps {
  presentation?: "inline" | "dialog";
  initialContent?: string;
  autoFocus?: boolean;
  expanded: boolean;
  saving: boolean;
  tags: string[];
  editorRef: RefObject<MarkdownEditorHandle | null>;
  onCancel?: () => void;
  onEmptyChange?: (isEmpty: boolean) => void;
  onDraftChange?: (markdown: string) => void;
  onExpandedChange?: (expanded: boolean) => void;
  onSave: (markdown: string) => void;
  onSaveFromEditor: () => void;
  onTagClick: (tag: string) => void;
  onAddTag: (tag: string) => void;
  onReplaceTag: (oldTag: string, newTag: string) => void;
}

export function MemoComposerSurface({
  presentation = "inline",
  initialContent = "",
  autoFocus = false,
  expanded,
  saving,
  tags,
  editorRef,
  onCancel,
  onEmptyChange,
  onDraftChange,
  onExpandedChange,
  onSave,
  onSaveFromEditor,
  onTagClick,
  onAddTag,
  onReplaceTag,
}: MemoComposerSurfaceProps) {
  const showComposerHeader = presentation === "inline" && expanded;

  const editorClassName =
    presentation === "inline"
      ? "border-0 rounded-none bg-transparent px-0 py-0"
      : "border-0 rounded-none bg-transparent px-0 py-0 min-h-0 flex-1";

  const editor = (
    <MemoEditorSurface
      editorRef={editorRef}
      headerLabel="新建笔记"
      initialContent={initialContent}
      tags={tags}
      saving={saving}
      mode="composer"
      scrollVariant={presentation === "dialog" ? "composer-dialog" : undefined}
      className={editorClassName}
      autoFocus={autoFocus}
      expanded={expanded}
      showHeader={showComposerHeader}
      showFooterSaveButton={presentation !== "dialog"}
      saveLabel="发送"
      saveAriaLabel="发送"
      placeholder="写点什么"
      onSave={onSave}
      onCancel={onCancel}
      onSaveFromEditor={onSaveFromEditor}
      onMarkdownChange={onDraftChange}
      onExpandedChange={onExpandedChange}
      onEmptyChange={onEmptyChange}
      onTagClick={onTagClick}
      onAddTag={onAddTag}
      onReplaceTag={onReplaceTag}
    />
  );

  if (presentation === "dialog") {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-3 max-lg:min-h-0">
        {editor}
      </div>
    );
  }

  return (
    <section className={WORKSPACE_INLINE_SECTION_PADDING_CLASS}>
      <article
        className={cn(
          "content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76",
          WORKSPACE_CARD_PADDING_CLASS,
        )}
      >
        {editor}
      </article>
    </section>
  );
}

export function MemoComposerSection({
  presentation = "inline",
  initialContent = "",
  autoFocus = false,
  expanded,
  overlayOpen,
  onExpandedChange,
  onCancel,
  onEmptyChange,
  onSaveSuccess,
  onDraftChange,
}: MemoComposerSectionProps) {
  const composer = useMemoComposer({
    initialExpanded: autoFocus,
    expanded,
    onExpandedChange,
    onSaveSuccess,
    draftMarkdown: initialContent,
    overlayOpen: overlayOpen ?? true,
  });

  return (
    <MemoComposerSurface
      presentation={presentation}
      initialContent={initialContent}
      autoFocus={autoFocus}
      expanded={composer.isExpanded}
      saving={composer.saving}
      tags={composer.composerTags}
      editorRef={composer.editorRef}
      onCancel={onCancel}
      onEmptyChange={onEmptyChange}
      onDraftChange={onDraftChange}
      onExpandedChange={composer.handleExpandedChange}
      onSave={composer.handleSave}
      onSaveFromEditor={composer.handleSaveFromEditor}
      onTagClick={composer.setSelectedTag}
      onAddTag={composer.handleAddTag}
      onReplaceTag={composer.handleReplaceTag}
    />
  );
}
