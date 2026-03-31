"use client";

import type { RefObject } from "react";

import {
  MarkdownEditor,
  type MarkdownEditorHandle,
} from "@/features/editor/components/markdown-editor";
import type { MarkdownEditorProps } from "@/features/editor/model/editor.types";
import { MemoEditorHeaderActions } from "@/features/workspace/memos/components/memo-editor-header-actions";
import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";

interface MemoEditorSurfaceProps {
  editorRef: RefObject<MarkdownEditorHandle | null>;
  timestamp: string;
  initialContent: string;
  tags: string[];
  saving: boolean;
  scrollVariant?: MarkdownEditorProps["scrollVariant"];
  className?: string;
  onSave: (markdown: string) => void;
  onCancel: () => void;
  onSaveFromEditor: () => void;
  onMarkdownChange: (markdown: string) => void;
  onTagClick: (tag: string) => void;
  onAddTag: (tag: string) => void;
  onReplaceTag: (oldTag: string, newTag: string) => void;
}

export function MemoEditorSurface({
  editorRef,
  timestamp,
  initialContent,
  tags,
  saving,
  scrollVariant,
  className,
  onSave,
  onCancel,
  onSaveFromEditor,
  onMarkdownChange,
  onTagClick,
  onAddTag,
  onReplaceTag,
}: MemoEditorSurfaceProps) {
  return (
    <>
      <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
        <span>{timestamp}</span>
        <MemoEditorHeaderActions
          onCancel={onCancel}
          onSave={onSaveFromEditor}
          saving={saving}
          saveAriaLabel="保存修改"
        />
      </div>
      <MarkdownEditor
        ref={editorRef}
        initialContent={initialContent}
        onSave={onSave}
        onCancel={onCancel}
        onMarkdownChange={onMarkdownChange}
        saving={saving}
        autoFocus
        autoFocusPosition="start"
        mode="editor"
        scrollVariant={scrollVariant}
        saveLabel="保存修改"
        hideBottomActions
        className={className}
        footerSlotBeforeControls={
          <MemoTagBar
            tags={tags}
            onTagClick={onTagClick}
            editable
            onAddTag={onAddTag}
            onReplaceTag={onReplaceTag}
          />
        }
      />
    </>
  );
}
