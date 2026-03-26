"use client";

import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Bold, Check, Code, Italic, X } from "lucide-react";
import { Extension, type JSONContent } from "@tiptap/core";
import { Mathematics } from "@tiptap/extension-mathematics";
import Placeholder from "@tiptap/extension-placeholder";
import { Table, TableCell, TableHeader, TableRow } from "@tiptap/extension-table";
import TaskItem from "@tiptap/extension-task-item";
import TaskList from "@tiptap/extension-task-list";
import { Markdown } from "@tiptap/markdown";
import { EditorContent, useEditor, useEditorState } from "@tiptap/react";
import { BubbleMenu } from "@tiptap/react/menus";
import StarterKit from "@tiptap/starter-kit";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

export interface MarkdownEditorHandle {
  getMarkdown: () => string;
  clear: () => void;
  focus: () => void;
}

type InteractionContext = {
  saving: boolean;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
};

const SaveKeymap = Extension.create<{
  getInteraction: () => InteractionContext;
}>({
  name: "weimoSaveKeymap",
  addOptions() {
    return {
      getInteraction: () =>
        ({
          saving: false,
          onSave: () => {},
        }) satisfies InteractionContext,
    };
  },
  addKeyboardShortcuts() {
    return {
      "Mod-s": () => {
        const ctx = this.options.getInteraction();
        if (ctx.saving) return true;
        ctx.onSave(this.editor.getMarkdown());
        return true;
      },
      Escape: () => {
        const ctx = this.options.getInteraction();
        if (!ctx.onCancel) return false;
        ctx.onCancel();
        return true;
      },
    };
  },
});

const EMPTY_EDITOR_DOCUMENT = {
  type: "doc",
  content: [{ type: "paragraph" }],
} satisfies JSONContent;

interface MarkdownEditorProps {
  initialContent?: string;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
  onEmptyChange?: (isEmpty: boolean) => void;
  placeholder?: string;
  autoFocus?: boolean;
  saving?: boolean;
  className?: string;
  mode?: "composer" | "editor";
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  saveLabel?: string;
}

export const MarkdownEditor = forwardRef<MarkdownEditorHandle, MarkdownEditorProps>(
  function MarkdownEditor(
    {
      initialContent = "",
      onSave,
      onCancel,
      onEmptyChange,
      placeholder,
      autoFocus = false,
      saving = false,
      className,
      mode = "editor",
      expanded,
      onExpandedChange,
      saveLabel = "保存",
    },
    ref,
  ) {
    const hasInitialContent = initialContent.trim().length > 0;
    const initialEditorContent = hasInitialContent
      ? initialContent
      : EMPTY_EDITOR_DOCUMENT;
    const [hasFocus, setHasFocus] = useState(autoFocus);
    const [internalExpanded, setInternalExpanded] = useState(autoFocus);
    const [isEmpty, setIsEmpty] = useState(!hasInitialContent);
    const interactionRef = useRef<InteractionContext>({
      saving,
      onSave,
      onCancel,
    });
    const emptyChangeRef = useRef(onEmptyChange);
    const reportedEmptyRef = useRef<boolean | null>(null);

    const isComposer = mode === "composer";
    const isExpanded = mode === "editor" ? true : (expanded ?? internalExpanded);
    const showControls = mode === "editor" || isExpanded || !isEmpty;

    function setExpanded(nextExpanded: boolean) {
      onExpandedChange?.(nextExpanded);
      if (expanded === undefined) {
        setInternalExpanded(nextExpanded);
      }
    }

    interactionRef.current = { saving, onSave, onCancel };
    emptyChangeRef.current = onEmptyChange;

    function syncEmptyState(nextIsEmpty: boolean) {
      setIsEmpty(nextIsEmpty);
      if (reportedEmptyRef.current === nextIsEmpty) {
        return;
      }
      reportedEmptyRef.current = nextIsEmpty;
      emptyChangeRef.current?.(nextIsEmpty);
    }

    const editor = useEditor({
      extensions: [
        StarterKit,
        Markdown.configure({
          markedOptions: { gfm: true },
        }),
        Mathematics.configure({
          katexOptions: { throwOnError: false },
        }),
        Table.configure({
          resizable: false,
        }),
        TableRow,
        TableHeader,
        TableCell,
        TaskList,
        TaskItem.configure({
          nested: true,
        }),
        Placeholder.configure({
          placeholder: placeholder ?? "",
        }),
        SaveKeymap.configure({
          getInteraction: () => interactionRef.current,
        }),
      ],
      content: initialEditorContent,
      contentType: hasInitialContent ? "markdown" : undefined,
      immediatelyRender: false,
      editorProps: {
        attributes: {
          class:
            "tiptap min-w-0 px-1 py-1 text-[15px] leading-7 text-foreground outline-none focus:outline-none",
        },
      },
      onFocus: () => {
        setHasFocus(true);
        setExpanded(true);
      },
      onBlur: () => setHasFocus(false),
      onCreate: ({ editor: created }) => {
        syncEmptyState(created.isEmpty);
      },
      onUpdate: ({ editor: current }) => {
        syncEmptyState(current.isEmpty);
      },
    });

    useEffect(() => {
      if (autoFocus && editor) {
        setExpanded(true);
        editor.commands.focus("end");
      }
    }, [autoFocus, editor]);

    useImperativeHandle(
      ref,
      () => ({
        getMarkdown: () => editor?.getMarkdown() ?? "",
        clear: () => {
          if (!editor) return;
          editor.commands.clearContent();
          syncEmptyState(true);
        },
        focus: () => {
          editor?.commands.focus();
        },
      }),
      [editor],
    );

    const toolbarState = useEditorState({
      editor,
      selector: ({ editor: current }) =>
        current
          ? {
              bold: current.isActive("bold"),
              italic: current.isActive("italic"),
              code: current.isActive("code"),
            }
          : null,
    });

    function handleSaveClick() {
      if (!editor || saving) return;
      onSave(editor.getMarkdown());
    }

    if (!editor) {
      return (
        <div
          className={cn(
            "rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4",
            className,
          )}
        >
          <div className="min-h-[120px] animate-pulse rounded-xl bg-muted/30" />
        </div>
      );
    }

    return (
      <div
        className={cn(
          "rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4 transition-colors",
          (hasFocus || showControls) && "border-primary/30 bg-panel-soft/78",
          className,
        )}
      >
        <BubbleMenu
          editor={editor}
          className="bubble-menu flex items-center gap-0.5 rounded-[1rem] border border-border/80 bg-panel/95 p-1 shadow-md backdrop-blur-sm"
        >
          <Button
            size="icon"
            variant={toolbarState?.bold ? "secondary" : "ghost"}
            type="button"
            className="h-8 w-8"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleBold().run()}
            title="粗体"
          >
            <Bold className="h-4 w-4" />
          </Button>
          <Button
            size="icon"
            variant={toolbarState?.italic ? "secondary" : "ghost"}
            type="button"
            className="h-8 w-8"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleItalic().run()}
            title="斜体"
          >
            <Italic className="h-4 w-4" />
          </Button>
          <Button
            size="icon"
            variant={toolbarState?.code ? "secondary" : "ghost"}
            type="button"
            className="h-8 w-8"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleCode().run()}
            title="行内代码"
          >
            <Code className="h-4 w-4" />
          </Button>
        </BubbleMenu>

        <div
          className={cn(
            isComposer
              ? showControls
                ? "min-h-[120px]"
                : "min-h-[44px]"
              : showControls
                ? "min-h-[220px]"
                : "min-h-[128px]",
          )}
        >
          <EditorContent editor={editor} />
        </div>

        <AnimatePresence initial={false}>
          {showControls ? (
            <motion.div
              initial={{ height: 0, opacity: 0 }}
              animate={{ height: "auto", opacity: 1 }}
              exit={{ height: 0, opacity: 0 }}
              transition={{ duration: 0.2, ease: "easeOut" }}
              className="overflow-hidden"
            >
              <div
                className={cn(
                  "border-t border-border/70",
                  isComposer ? "mt-3 space-y-3 pt-3" : "mt-4 space-y-4 pt-4",
                )}
              >
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="flex flex-wrap items-center gap-1">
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
            </motion.div>
          ) : null}
        </AnimatePresence>
      </div>
    );
  },
);

MarkdownEditor.displayName = "MarkdownEditor";
