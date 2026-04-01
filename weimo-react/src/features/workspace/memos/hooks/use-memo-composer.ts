"use client";

import { useRef, useState } from "react";
import { toast } from "sonner";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { parseMemoEditorContent } from "@/features/workspace/memos/lib/memo-mapper";
import { appendMemoTag, replaceMemoTag } from "@/features/workspace/memos/lib/memo-tag-draft";
import { useCreateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { toUserMessage } from "@/infra/utils/error";

interface UseMemoComposerOptions {
  initialExpanded?: boolean;
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  onSaveSuccess?: () => void;
}

export function useMemoComposer({
  initialExpanded = false,
  expanded,
  onExpandedChange,
  onSaveSuccess,
}: UseMemoComposerOptions) {
  const createMemoMutation = useCreateMemoMutation();
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const [internalExpanded, setInternalExpanded] = useState(initialExpanded);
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
          ...parsed.tags.filter((tag) => tag !== "无"),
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
    const markdown = editorRef.current?.getMarkdown();
    if (markdown !== undefined) {
      void handleSave(markdown);
    }
  }

  return {
    editorRef,
    setSelectedTag,
    composerTags,
    isExpanded,
    saving: createMemoMutation.isPending,
    handleExpandedChange,
    handleAddTag,
    handleReplaceTag,
    handleSave,
    handleSaveFromEditor,
  };
}
