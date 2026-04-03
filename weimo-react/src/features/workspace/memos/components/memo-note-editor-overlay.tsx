"use client";

import type { RefObject } from "react";

import type { MarkdownEditorHandle } from "@/features/editor/components/markdown-editor";
import { MemoEditorSurface } from "@/features/workspace/memos/components/memo-editor-surface";
import { ResponsiveEditorOverlay } from "@/features/workspace/memos/components/responsive-editor-overlay";
import {
  editorOverlaySurfacePreset,
  editorOverlaySurfacePresets,
} from "@/shared/ui/editor-surface-presets";

const overlayEditorClassName =
  "border-0 rounded-none bg-transparent px-0 py-0 min-h-0 flex-1";

interface MemoNoteEditorOverlayBaseProps {
  open: boolean;
  initialContent: string;
  tags: string[];
  saving: boolean;
  editorRef: RefObject<MarkdownEditorHandle | null>;
  onOpenChange: (open: boolean) => void;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
  onSaveFromEditor: () => void;
  onDraftChange: (markdown: string) => void;
  onTagClick: (tag: string) => void;
  onAddTag: (tag: string) => void;
  onReplaceTag: (oldTag: string, newTag: string) => void;
}

interface MemoCreateEditorOverlayProps extends MemoNoteEditorOverlayBaseProps {
  variant: "create";
  autoFocus?: boolean;
  expanded: boolean;
  onExpandedChange?: (expanded: boolean) => void;
}

interface MemoEditEditorOverlayProps extends MemoNoteEditorOverlayBaseProps {
  variant: "edit";
}

export type MemoNoteEditorOverlayProps =
  | MemoCreateEditorOverlayProps
  | MemoEditEditorOverlayProps;

export function MemoNoteEditorOverlay(props: MemoNoteEditorOverlayProps) {
  const isCreate = props.variant === "create";
  const title = isCreate ? "新建笔记" : "编辑笔记";
  const actionLabel = isCreate ? "发送" : "保存修改";
  const surfacePreset = isCreate
    ? editorOverlaySurfacePreset
    : editorOverlaySurfacePresets.compact;
  const editorVariantProps = isCreate
    ? {
        mode: "composer" as const,
        scrollVariant: "composer-dialog" as const,
        autoFocus: props.autoFocus ?? true,
        expanded: props.expanded,
        onExpandedChange: props.onExpandedChange,
        saveLabel: "发送",
        saveAriaLabel: "发送",
        placeholder: "写点什么",
      }
    : {
        mode: "editor" as const,
        autoFocus: true,
        saveAriaLabel: "保存修改",
      };

  return (
    <ResponsiveEditorOverlay
      open={props.open}
      onOpenChange={props.onOpenChange}
      title={title}
      surfacePreset={surfacePreset}
      topBarAction={{
        ariaLabel: actionLabel,
        disabled: props.saving,
        onAction: props.onSaveFromEditor,
      }}
    >
      <MemoEditorSurface
        editorRef={props.editorRef}
        initialContent={props.initialContent}
        tags={props.tags}
        saving={props.saving}
        className={overlayEditorClassName}
        showHeader={false}
        showFooterSaveButton={false}
        onSave={props.onSave}
        onCancel={props.onCancel}
        onSaveFromEditor={props.onSaveFromEditor}
        onMarkdownChange={props.onDraftChange}
        onTagClick={props.onTagClick}
        onAddTag={props.onAddTag}
        onReplaceTag={props.onReplaceTag}
        {...editorVariantProps}
      />
    </ResponsiveEditorOverlay>
  );
}
