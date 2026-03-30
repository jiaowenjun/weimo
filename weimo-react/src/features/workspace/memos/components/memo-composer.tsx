"use client";

import { useRef, useState } from "react";
import { AnimatePresence, m } from "framer-motion";
import { toast } from "sonner";

import { collapsePreset } from "@/shared/motion/presets";
import { MarkdownEditor, type MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import type { TagTree } from "@/features/workspace/model/workspace.types";
import { MemoEditorHeaderActions } from "@/features/workspace/memos/components/memo-editor-header-actions";
import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";
import { useCreateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import { parseMemoEditorContent } from "@/features/workspace/memos/lib/memo-mapper";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { toUserMessage } from "@/infra/utils/error";

interface MemoComposerSectionProps {
  presentation?: "inline" | "dialog";
  tagTree?: TagTree;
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
  tagTree,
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
    setComposerTags((prev) => (prev.includes(tag) ? prev : [...prev, tag]));
  }

  function handleReplaceTag(oldTag: string, newTag: string) {
    setComposerTags((prev) => {
      const idx = prev.indexOf(oldTag);
      if (idx === -1) return prev;
      const next = [...prev];
      next[idx] = newTag;
      const seen = new Set<string>();
      return next.filter((t) => {
        if (seen.has(t)) return false;
        seen.add(t);
        return true;
      });
    });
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

  const composerHeader = (
    <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
      <span>新建笔记</span>
      <MemoEditorHeaderActions
        onCancel={onCancel}
        onSave={handleSaveFromEditor}
        saving={createMemoMutation.isPending}
        saveAriaLabel="发送"
      />
    </div>
  );

  const editorClassName =
    presentation === "inline"
      ? "border-0 rounded-none bg-transparent px-0 py-0"
      : "border-0 rounded-none bg-transparent px-0 py-0 max-lg:min-h-0 max-lg:flex-1";

  const composerTagBar = (
    <AnimatePresence initial={false}>
      {isExpanded ? (
        <m.div
          key="composer-tags"
          initial={collapsePreset.initial}
          animate={collapsePreset.animate}
          exit={collapsePreset.exit}
          transition={collapsePreset.transition}
          className="overflow-hidden"
        >
          <MemoTagBar
            tags={composerTags}
            onTagClick={setSelectedTag}
            editable
            onAddTag={handleAddTag}
            onReplaceTag={handleReplaceTag}
          />
        </m.div>
      ) : null}
    </AnimatePresence>
  );

  const editor = (
    <MarkdownEditor
      ref={editorRef}
      tagTree={tagTree}
      initialContent={initialContent}
      onSave={handleSave}
      onCancel={onCancel}
      onMarkdownChange={onDraftChange}
      saving={createMemoMutation.isPending}
      mode="composer"
      scrollVariant={presentation === "dialog" ? "composer-dialog" : undefined}
      autoFocus={autoFocus}
      expanded={isExpanded}
      onExpandedChange={handleExpandedChange}
      onEmptyChange={onEmptyChange}
      saveLabel="发送"
      placeholder="写点什么"
      hideBottomActions
      footerSlotBeforeControls={composerTagBar}
      className={editorClassName}
    />
  );

  if (presentation === "dialog") {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-3 max-lg:min-h-0">
        {showComposerHeader ? composerHeader : null}
        {editor}
      </div>
    );
  }

  return (
    <section className="border-b border-border/70 px-4 py-5 lg:px-6">
      <article className="content-auto-card w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-primary/25 bg-background/76 px-4 py-4 lg:px-5">
        <AnimatePresence initial={false}>
          {showComposerHeader ? (
            <m.div
              key="composer-header"
              initial={collapsePreset.initial}
              animate={collapsePreset.animate}
              exit={collapsePreset.exit}
              transition={collapsePreset.transition}
              className="shrink-0 overflow-hidden"
            >
              <div className="pb-3">{composerHeader}</div>
            </m.div>
          ) : null}
        </AnimatePresence>
        {editor}
      </article>
    </section>
  );
}
