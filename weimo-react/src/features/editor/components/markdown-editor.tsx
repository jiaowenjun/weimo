"use client";

import { forwardRef, useImperativeHandle } from "react";
import { Bold, Check, Code, Italic, X } from "lucide-react";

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

    return (
      <EditorShell
        editor={editor}
        editorRootRef={editorRootRef}
        editorViewportRef={editorViewportRef}
        hasFocus={hasFocus}
        showControls={showControls}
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
        controls={
          <div
            className={
              isComposer
                ? "mt-3 space-y-3 border-t border-border/70 pt-3"
                : "mt-3 space-y-3 border-t border-border/50 pt-3"
            }
          >
            <div className="flex flex-wrap items-center justify-between gap-3 max-lg:justify-end">
              <div className="hidden flex-wrap items-center gap-1 lg:flex">
                <Button
                  size="icon"
                  variant={toolbarState?.bold ? "secondary" : "ghost"}
                  type="button"
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => editor.chain().focus().toggleBold().run()}
                  title="粗体 (⌘B / Ctrl+B)"
                >
                  <Bold />
                </Button>
                <Button
                  size="icon"
                  variant={toolbarState?.italic ? "secondary" : "ghost"}
                  type="button"
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => editor.chain().focus().toggleItalic().run()}
                  title="斜体 (⌘I / Ctrl+I)"
                >
                  <Italic />
                </Button>
                <Button
                  size="icon"
                  variant={toolbarState?.code ? "secondary" : "ghost"}
                  type="button"
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => editor.chain().focus().toggleCode().run()}
                  title="行内代码 (⌘E / Ctrl+E)"
                >
                  <Code />
                </Button>
              </div>

              <div className="flex flex-wrap items-center gap-2">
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
          </div>
        }
      />
    );
  },
);

MarkdownEditor.displayName = "MarkdownEditor";
