"use client";

import { useState } from "react";
import { motion } from "framer-motion";
import { toast } from "sonner";

import { useCreateMemoMutation } from "@/hooks/use-weimo-data";
import { parseMemoEditorContent } from "@/lib/memo";
import { toUserMessage } from "@/lib/error";
import { MarkdownEditor } from "@/components/workspace/markdown-editor";

export function MemoComposer() {
  const createMemoMutation = useCreateMemoMutation();
  const [draft, setDraft] = useState("");
  const [expanded, setExpanded] = useState(false);

  async function handleSave() {
    if (!draft.trim()) {
      toast.error("请先输入笔记内容");
      return;
    }

    try {
      await createMemoMutation.mutateAsync(parseMemoEditorContent(draft));
      setDraft("");
      setExpanded(false);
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
          value={draft}
          onChange={setDraft}
          onSave={handleSave}
          saving={createMemoMutation.isPending}
          mode="composer"
          expanded={expanded}
          onExpandedChange={setExpanded}
          saveLabel="发送"
          placeholder="在这里写下今天的想法、摘录或待办。末尾用 #写作/随想 #项目 这样的标签收束。"
          className="bg-background/74 px-5"
        />
      </div>
    </motion.section>
  );
}
