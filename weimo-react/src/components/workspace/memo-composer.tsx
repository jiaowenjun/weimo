"use client";

import { useState } from "react";
import { toast } from "sonner";

import { useCreateMemoMutation } from "@/hooks/use-weimo-data";
import { parseMemoEditorContent } from "@/lib/memo";
import { toUserMessage } from "@/lib/error";
import { MarkdownEditor } from "@/components/workspace/markdown-editor";

export function MemoComposer() {
  const createMemoMutation = useCreateMemoMutation();
  const [draft, setDraft] = useState("");

  async function handleSave() {
    if (!draft.trim()) {
      toast.error("请先输入笔记内容");
      return;
    }

    try {
      await createMemoMutation.mutateAsync(parseMemoEditorContent(draft));
      setDraft("");
      toast.success("笔记已保存");
    } catch (error) {
      toast.error(toUserMessage(error, "保存失败"));
    }
  }

  return (
    <section className="space-y-3 rounded-[2rem] border border-border/70 bg-panel px-4 py-4 shadow-soft sm:px-5">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
            Quick Write
          </p>
          <h2 className="mt-1 text-lg font-semibold tracking-[-0.02em]">快速记录</h2>
        </div>
        <p className="text-sm text-muted-foreground">
          聚焦后可使用工具栏，或使用 ⌘S / Ctrl+S 保存。
        </p>
      </div>

      <MarkdownEditor
        value={draft}
        onChange={setDraft}
        onSave={handleSave}
        saving={createMemoMutation.isPending}
        placeholder="在这里写下今天的想法、摘录或待办。末尾用 #写作/随想 #项目 这样的标签收束。"
      />
    </section>
  );
}
