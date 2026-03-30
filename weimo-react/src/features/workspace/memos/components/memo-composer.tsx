"use client";

import { useRef, useState } from "react";
import { toast } from "sonner";

import { MarkdownEditor, type MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import type { TagTree } from "@/features/workspace/model/workspace.types";
import { useCreateMemoMutation } from "@/features/workspace/memos/query/use-memo-mutations";
import { parseMemoEditorContent } from "@/features/workspace/memos/lib/memo-mapper";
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
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const [internalExpanded, setInternalExpanded] = useState(autoFocus);
  const isExpanded = expanded ?? internalExpanded;

  function handleExpandedChange(nextExpanded: boolean) {
    onExpandedChange?.(nextExpanded);
    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }

  async function handleSave(markdown: string) {
    if (!markdown.trim()) {
      toast.error("请先输入笔记内容");
      return;
    }

    try {
      await createMemoMutation.mutateAsync(parseMemoEditorContent(markdown));
      editorRef.current?.clear();
      handleExpandedChange(false);
      onSaveSuccess?.();
      toast.success("笔记已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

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
      className={
        presentation === "inline"
          ? "bg-background/74 px-5"
          : "bg-background/74 px-4 lg:px-5 max-lg:min-h-0 max-lg:flex-1"
      }
    />
  );

  if (presentation === "dialog") {
    return editor;
  }

  return (
    <section className="border-b border-border/70 px-4 py-5 lg:px-6">
      {editor}
    </section>
  );
}
