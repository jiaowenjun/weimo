"use client";

import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { useMemoComposer } from "@/features/workspace/memos/hooks/use-memo-composer";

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
  const isExpanded = composer.isExpanded;

  const showComposerHeader = presentation === "dialog" || isExpanded;

  const editorClassName =
    presentation === "inline"
      ? "border-0 rounded-none bg-transparent px-0 py-0"
      : "border-0 rounded-none bg-transparent px-0 py-0 min-h-0 flex-1";

  const editor = (
    <MemoEditorSurface
      editorRef={composer.editorRef}
      headerLabel="新建笔记"
      initialContent={initialContent}
      tags={composer.composerTags}
      saving={composer.saving}
      mode="composer"
      scrollVariant={presentation === "dialog" ? "composer-dialog" : undefined}
      className={editorClassName}
      autoFocus={autoFocus}
      expanded={isExpanded}
      showHeader={showComposerHeader}
      headerVariant={presentation === "dialog" ? "modal" : "inline"}
      showHeaderConfirmButton={presentation === "dialog"}
      showFooterSaveButton={presentation !== "dialog"}
      saveLabel="发送"
      saveAriaLabel="发送"
      placeholder="写点什么"
      onSave={composer.handleSave}
      onCancel={onCancel}
      onSaveFromEditor={composer.handleSaveFromEditor}
      onMarkdownChange={onDraftChange}
      onExpandedChange={composer.handleExpandedChange}
      onEmptyChange={onEmptyChange}
      onTagClick={composer.setSelectedTag}
      onAddTag={composer.handleAddTag}
      onReplaceTag={composer.handleReplaceTag}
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
    <section className="border-b border-border/70 px-4 py-5 lg:px-6">
      <article className="content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76 px-4 py-4 lg:px-5">
        {editor}
      </article>
    </section>
  );
}
