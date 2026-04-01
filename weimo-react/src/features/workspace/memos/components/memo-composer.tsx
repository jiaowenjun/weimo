"use client";

import { useRef, useState } from "react";
import { toast } from "sonner";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { useCreateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import { appendMemoTag, replaceMemoTag } from "@/features/workspace/memos/lib/memo-tag-draft";
import { parseMemoEditorContent } from "@/features/workspace/memos/lib/memo-mapper";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { toUserMessage } from "@/infra/utils/error";

interface MemoComposerSectionProps {
  presentation?: "inline" | "dialog";
  initialContent?: string;
  autoFocus?: boolean;
  expanded?: boolean;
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
  onExpandedChange,
  onCancel,
  onEmptyChange,
  onSaveSuccess,
  onDraftChange,
}: MemoComposerSectionProps) {
  const createMemoMutation = useCreateMemoMutation();
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const [internalExpanded, setInternalExpanded] = useState(autoFocus);
  const [composerTags, setComposerTags] = useState<string[]>([]);
  const isExpanded = expanded ?? internalExpanded;

  function handleExpandedChange(nextExpanded: boolean) {
    onExpandedChange?.(nextExpanded);
    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }

  function handleAddTag(tag: string) {
    setComposerTags((prev) => appendMemoTag(prev, tag));
  }

  function handleReplaceTag(oldTag: string, newTag: string) {
    setComposerTags((prev) => replaceMemoTag(prev, oldTag, newTag));
  }

  async function handleSave(markdown: string) {
    if (!markdown.trim()) {
      toast.error("请先输入笔记内容");
      return;
    }

    try {
      const parsed = parseMemoEditorContent(markdown);
      if (composerTags.length > 0) {
        const merged = [...new Set([
          ...parsed.tags.filter((t) => t !== "无"),
          ...composerTags,
        ])];
        parsed.tags = merged.length > 0 ? merged : ["无"];
      }
      await createMemoMutation.mutateAsync(parsed);
      editorRef.current?.clear();
      setComposerTags([]);
      handleExpandedChange(false);
      onSaveSuccess?.();
      toast.success("笔记已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

  function handleSaveFromEditor() {
    const md = editorRef.current?.getMarkdown();
    if (md !== undefined) {
      void handleSave(md);
    }
  }

  const showComposerHeader = presentation === "dialog" || isExpanded;

  const editorClassName =
    presentation === "inline"
      ? "border-0 rounded-none bg-transparent px-0 py-0"
      : "border-0 rounded-none bg-transparent px-0 py-0 max-lg:min-h-0 max-lg:flex-1";

  const editor = (
    <MemoEditorSurface
      editorRef={editorRef}
      headerLabel="新建笔记"
      initialContent={initialContent}
      tags={composerTags}
      saving={createMemoMutation.isPending}
      mode="composer"
      scrollVariant={presentation === "dialog" ? "composer-dialog" : undefined}
      className={editorClassName}
      autoFocus={autoFocus}
      expanded={isExpanded}
      showHeader={showComposerHeader}
      showTagBar={isExpanded}
      saveLabel="发送"
      saveAriaLabel="发送"
      placeholder="写点什么"
      onSave={handleSave}
      onCancel={onCancel}
      onSaveFromEditor={handleSaveFromEditor}
      onMarkdownChange={onDraftChange}
      onExpandedChange={handleExpandedChange}
      onEmptyChange={onEmptyChange}
      onTagClick={setSelectedTag}
      onAddTag={handleAddTag}
      onReplaceTag={handleReplaceTag}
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
