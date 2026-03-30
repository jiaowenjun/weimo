"use client";

import { forwardRef, useImperativeHandle } from "react";
import { Check, X } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { EditorBubbleMenu } from "@/features/editor/components/editor-bubble-menu";
import { EditorShell } from "@/features/editor/components/editor-shell";
import { TagCompletionPopover } from "@/features/editor/components/tag-completion-popover";
import { useWeimoEditor } from "@/features/editor/hooks/use-editor-instance";
import type {
  MarkdownEditorHandle,
  MarkdownEditorProps,
} from "@/features/editor/model/editor.types";

export type { MarkdownEditorHandle } from "@/features/editor/model/editor.types";

export const MarkdownEditor = forwardRef<MarkdownEditorHandle, MarkdownEditorProps>(
  function MarkdownEditor(
    {
      className,
      onCancel,
      saving = false,
      saveLabel = "保存",
      mode = "editor",
      footerSlotBeforeControls,
      hideBottomActions = false,
      ...props
    },
    ref,
  ) {
    const {
      editor,
      editorRootRef,
      editorViewportRef,
      hasFocus,
      isComposer,
      showControls,
      viewportHeightClass,
      completion,
      completionPopup,
      completionWindowStart,
      visibleSuggestions,
      toolbarState,
      handleSaveClick,
      updateCompletionSelection,
      acceptSelectedCompletion,
      completionItemLabel,
      clear,
      focus,
      getMarkdown,
    } = useWeimoEditor({
      ...props,
      className,
      onCancel,
      saving,
      saveLabel,
      mode,
    });

    useImperativeHandle(
      ref,
      () => ({
        getMarkdown,
        clear,
        focus,
      }),
      [clear, focus, getMarkdown],
    );

    if (!editor) {
      return (
        <div className="rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4">
          <div className="min-h-[120px] animate-pulse rounded-xl bg-muted/30" />
        </div>
      );
    }

    const effectiveShowControls = hideBottomActions ? false : showControls;

    const controls = hideBottomActions ? undefined : (
      <div
        className={
          isComposer
            ? "mt-3 space-y-3 border-t border-border/70 pt-3"
            : "mt-3 space-y-3 border-t border-border/50 pt-3"
        }
      >
        <div className="flex flex-wrap items-center justify-end gap-2">
          {onCancel ? (
            <Button
              type="button"
              size="sm"
              variant="ghost"
              onMouseDown={(event) => event.preventDefault()}
              onClick={onCancel}
            >
              <X />
              取消
            </Button>
          ) : null}
          <Button
            type="button"
            size="sm"
            onMouseDown={(event) => event.preventDefault()}
            onClick={handleSaveClick}
            disabled={saving}
          >
            <Check />
            {saving ? "保存中…" : saveLabel}
          </Button>
        </div>
      </div>
    );

    return (
      <EditorShell
        editor={editor}
        editorRootRef={editorRootRef}
        editorViewportRef={editorViewportRef}
        hasFocus={hasFocus}
        showControls={effectiveShowControls}
        viewportHeightClass={viewportHeightClass}
        className={className}
        bubbleMenu={<EditorBubbleMenu editor={editor} toolbarState={toolbarState} />}
        completion={
          <TagCompletionPopover
            completion={completion}
            completionPopup={completionPopup}
            completionWindowStart={completionWindowStart}
            visibleSuggestions={visibleSuggestions}
            getItemLabel={completionItemLabel}
            onHoverSelect={updateCompletionSelection}
            onSelect={acceptSelectedCompletion}
          />
        }
        footerBeforeControls={footerSlotBeforeControls}
        controls={controls}
      />
    );
  },
);

MarkdownEditor.displayName = "MarkdownEditor";
