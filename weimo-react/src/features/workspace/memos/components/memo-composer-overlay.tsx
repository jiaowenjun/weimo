"use client";

import { MemoComposerSurface } from "@/features/workspace/memos/components/memo-composer";
import { useMemoComposer } from "@/features/workspace/memos/hooks/use-memo-composer";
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
  const composer = useMemoComposer({
    initialExpanded: true,
    onSaveSuccess: () => onOpenChange(false),
    draftMarkdown: initialContent,
    overlayOpen: open,
  });

  return (
    <ResponsiveEditorOverlay
      open={open}
      onOpenChange={onOpenChange}
      title="新建笔记"
      description="在弹层中编写笔记并选择标签。"
      topBarAction={{
        ariaLabel: "发送",
        disabled: composer.saving,
        onAction: composer.handleSaveFromEditor,
      }}
    >
      <MemoComposerSurface
        presentation="dialog"
        initialContent={initialContent}
        autoFocus
        expanded={composer.isExpanded}
        saving={composer.saving}
        tags={composer.composerTags}
        editorRef={composer.editorRef}
        onCancel={() => onOpenChange(false)}
        onDraftChange={onDraftChange}
        onExpandedChange={composer.handleExpandedChange}
        onSave={composer.handleSave}
        onSaveFromEditor={composer.handleSaveFromEditor}
        onTagClick={composer.setSelectedTag}
        onAddTag={composer.handleAddTag}
        onReplaceTag={composer.handleReplaceTag}
      />
    </ResponsiveEditorOverlay>
  );
}
