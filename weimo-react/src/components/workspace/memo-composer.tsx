"use client";

import { useRef, useState } from "react";
import { motion } from "framer-motion";
import { toast } from "sonner";

import { useCreateMemoMutation } from "@/hooks/use-weimo-data";
import { parseMemoEditorContent } from "@/lib/memo";
import { toUserMessage } from "@/lib/error";
import {
  MarkdownEditor,
  type MarkdownEditorHandle,
} from "@/components/workspace/markdown-editor";

interface MemoComposerProps {
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  onEmptyChange?: (isEmpty: boolean) => void;
}

export function MemoComposer({
  expanded,
  onExpandedChange,
  onEmptyChange,
}: MemoComposerProps) {
  const createMemoMutation = useCreateMemoMutation();
  const editorRef = useRef<MarkdownEditorHandle>(null);
  const [internalExpanded, setInternalExpanded] = useState(false);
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
      toast.success("笔记已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

  return (
    <motion.section
      layout
      transition={{ duration: 0.2, ease: "easeOut" }}
      className="border-b border-border/70 px-4 py-5 sm:px-6"
    >
      <div className="pr-3">
        <MarkdownEditor
          ref={editorRef}
          onSave={handleSave}
          saving={createMemoMutation.isPending}
          mode="composer"
          expanded={isExpanded}
          onExpandedChange={handleExpandedChange}
          onEmptyChange={onEmptyChange}
          saveLabel="发送"
          placeholder="在这里写下今天的想法、摘录或待办。末尾用 #写作/随想 #项目 这样的标签收束。"
          className="bg-background/74 px-5"
        />
      </div>
    </motion.section>
  );
}
