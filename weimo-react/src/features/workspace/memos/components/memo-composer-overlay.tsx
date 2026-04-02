"use client";

import { MemoComposerSection } from "@/features/workspace/memos/components/memo-composer";
import { ResponsiveEditorOverlay } from "@/features/workspace/memos/components/responsive-editor-overlay";

interface MemoComposerOverlayProps {
  open: boolean;
  initialContent: string;
  onOpenChange: (open: boolean) => void;
  onDraftChange: (markdown: string) => void;
}

export function MemoComposerOverlay({
  open,
  initialContent,
  onOpenChange,
  onDraftChange,
}: MemoComposerOverlayProps) {
  return (
    <ResponsiveEditorOverlay
      open={open}
      onOpenChange={onOpenChange}
      title="新建笔记"
      description="在弹层中编写笔记并选择标签。"
    >
      <MemoComposerSection
        presentation="dialog"
        initialContent={initialContent}
        overlayOpen={open}
        autoFocus
        onCancel={() => onOpenChange(false)}
        onSaveSuccess={() => onOpenChange(false)}
        onDraftChange={onDraftChange}
      />
    </ResponsiveEditorOverlay>
  );
}
