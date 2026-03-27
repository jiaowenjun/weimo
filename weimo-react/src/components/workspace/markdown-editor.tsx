"use client";

import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { AnimatePresence, m } from "framer-motion";
import { Bold, Check, Code, Italic, X } from "lucide-react";
import { Extension, type Editor as TiptapEditor, type JSONContent } from "@tiptap/core";
import { Mathematics } from "@tiptap/extension-mathematics";
import Placeholder from "@tiptap/extension-placeholder";
import { TextSelection } from "@tiptap/pm/state";
import { Table, TableCell, TableHeader, TableRow } from "@tiptap/extension-table";
import TaskItem from "@tiptap/extension-task-item";
import TaskList from "@tiptap/extension-task-list";
import { Markdown } from "@tiptap/markdown";
import { EditorContent, useEditor, useEditorState } from "@tiptap/react";
import { BubbleMenu } from "@tiptap/react/menus";
import StarterKit from "@tiptap/starter-kit";

import { Button } from "@/components/ui/button";
import { useTagTreeQuery } from "@/hooks/use-weimo-data";
import {
  acceptSpaceAfterTrailingSlash,
  acceptSuggestion,
  sessionForCursor,
  type AcceptedTagCompletion,
  type TagCompletionSession,
  type TagCompletionSuggestion,
} from "@/lib/tag-completion";
import {
  collapsePreset,
  completionPanelPreset,
} from "@/lib/motion";
import type { TagTree } from "@/lib/types";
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

type TagCompletionPopupPosition = {
  top: number;
  left: number;
  maxWidth: number;
};

type EditorTagCompletionState = {
  key: string;
  session: TagCompletionSession;
  currentLine: string;
  lineFrom: number;
  lineTo: number;
  selected: number;
};

const MAX_VISIBLE_COMPLETION_ITEMS = 6;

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

function completionSessionKey(session: TagCompletionSession) {
  return [
    session.parentTag,
    session.currentPrefix,
    session.replaceStartCol,
    session.replaceEndCol,
    session.suggestions.map((item) => item.fullTag).join("\u0000"),
  ].join("|");
}

function buildTagCompletionState(
  editor: TiptapEditor,
  tagTree: TagTree,
): Omit<EditorTagCompletionState, "key" | "selected"> | null {
  const { doc, selection } = editor.state;
  if (!editor.isFocused || !selection.empty || !selection.$from.parent.isTextblock) {
    return null;
  }

  const fullText = doc.textBetween(0, doc.content.size, "\n", "\n");
  const textBeforeCursor = doc.textBetween(0, selection.from, "\n", "\n");
  if (countRows(textBeforeCursor) !== countRows(fullText)) {
    return null;
  }

  const parent = selection.$from.parent;
  const parentStart = selection.$from.start();
  const parentText = parent.textBetween(0, parent.content.size, undefined, "\n");
  const beforeCursorInParent = parent.textBetween(
    0,
    selection.$from.parentOffset,
    undefined,
    "\n",
  );
  const lineStartOffset = beforeCursorInParent.lastIndexOf("\n") + 1;
  const nextLineBreak = parentText.indexOf("\n", lineStartOffset);
  const lineEndOffset = nextLineBreak === -1 ? parentText.length : nextLineBreak;
  const currentLine = parentText.slice(lineStartOffset, lineEndOffset);
  const cursorCol = beforeCursorInParent.length - lineStartOffset;
  const session = sessionForCursor(tagTree, [currentLine], [0, cursorCol]);

  if (!session) {
    return null;
  }

  return {
    session,
    currentLine,
    lineFrom: parentStart + lineStartOffset,
    lineTo: parentStart + lineEndOffset,
  };
}

function buildTagCompletionPopupPosition(
  editor: TiptapEditor,
  root: HTMLDivElement,
  itemCount: number,
): TagCompletionPopupPosition | null {
  const { selection } = editor.state;
  if (!editor.isFocused || !selection.empty) {
    return null;
  }

  const rootRect = root.getBoundingClientRect();
  if (rootRect.width <= 0 || rootRect.height <= 0) {
    return null;
  }

  let cursorCoords: { left: number; top: number; bottom: number };
  try {
    cursorCoords = editor.view.coordsAtPos(selection.from);
  } catch {
    return null;
  }

  const estimatedHeight = Math.min(itemCount, MAX_VISIBLE_COMPLETION_ITEMS) * 40 + 22;
  const estimatedWidth = Math.min(320, Math.max(220, rootRect.width - 24));
  let left = cursorCoords.left - rootRect.left;
  let top = cursorCoords.bottom - rootRect.top + 10;

  if (left + estimatedWidth > rootRect.width - 8) {
    left = Math.max(8, rootRect.width - estimatedWidth - 8);
  } else {
    left = Math.max(8, left);
  }

  if (top + estimatedHeight > rootRect.height - 8) {
    top = Math.max(8, cursorCoords.top - rootRect.top - estimatedHeight - 10);
  }

  return {
    top,
    left,
    maxWidth: Math.max(160, rootRect.width - left - 8),
  };
}

function countRows(input: string) {
  return input.split("\n").length - 1;
}

function visibleCompletionWindow(total: number, selected: number) {
  if (total <= MAX_VISIBLE_COMPLETION_ITEMS) {
    return [0, total] as const;
  }

  const half = Math.floor(MAX_VISIBLE_COMPLETION_ITEMS / 2);
  let start = Math.max(0, selected - half);
  if (start + MAX_VISIBLE_COMPLETION_ITEMS > total) {
    start = total - MAX_VISIBLE_COMPLETION_ITEMS;
  }

  return [start, start + MAX_VISIBLE_COMPLETION_ITEMS] as const;
}

function completionItemLabel(item: TagCompletionSuggestion) {
  return item.hasChildren ? `${item.label}/` : item.label;
}

function hasShortcutModifiers(event: KeyboardEvent) {
  return event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
}

interface MarkdownEditorProps {
  initialContent?: string;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
  onMarkdownChange?: (markdown: string) => void;
  onEmptyChange?: (isEmpty: boolean) => void;
  placeholder?: string;
  autoFocus?: boolean;
  autoFocusPosition?: "start" | "end";
  saving?: boolean;
  className?: string;
  mode?: "composer" | "editor";
  scrollVariant?: "composer-inline" | "composer-dialog" | "editor";
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  saveLabel?: string;
}

function resolveScrollVariant(
  mode: MarkdownEditorProps["mode"],
  scrollVariant?: MarkdownEditorProps["scrollVariant"],
) {
  if (scrollVariant) {
    return scrollVariant;
  }

  return mode === "composer" ? "composer-inline" : "editor";
}

function editorViewportHeightClass(
  scrollVariant: NonNullable<MarkdownEditorProps["scrollVariant"]>,
  showControls: boolean,
) {
  if (scrollVariant === "composer-inline") {
    return showControls
      ? "min-h-[120px] max-h-[min(42dvh,22rem)]"
      : "min-h-[44px]";
  }

  if (scrollVariant === "composer-dialog") {
    return "min-h-[160px] max-h-[min(55dvh,30rem)]";
  }

  return "min-h-[220px] max-h-[min(60dvh,34rem)]";
}

export const MarkdownEditor = forwardRef<MarkdownEditorHandle, MarkdownEditorProps>(
  function MarkdownEditor(
    {
      initialContent = "",
      onSave,
      onCancel,
      onMarkdownChange,
      onEmptyChange,
      placeholder,
      autoFocus = false,
      autoFocusPosition = "end",
      saving = false,
      className,
      mode = "editor",
      scrollVariant,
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
    const [completion, setCompletion] = useState<EditorTagCompletionState | null>(null);
    const [completionPopup, setCompletionPopup] =
      useState<TagCompletionPopupPosition | null>(null);
    const interactionRef = useRef<InteractionContext>({
      saving,
      onSave,
      onCancel,
    });
    const emptyChangeRef = useRef(onEmptyChange);
    const markdownChangeRef = useRef(onMarkdownChange);
    const reportedEmptyRef = useRef<boolean | null>(null);
    const reportedMarkdownRef = useRef<string | null>(null);
    const editorRootRef = useRef<HTMLDivElement>(null);
    const editorViewportRef = useRef<HTMLDivElement>(null);
    const editorRef = useRef<TiptapEditor | null>(null);
    const tagTreeRef = useRef<TagTree | null>(null);
    const completionRef = useRef<EditorTagCompletionState | null>(null);
    const completionFrameRef = useRef<number | null>(null);
    const { data: tagTree } = useTagTreeQuery();

    const isComposer = mode === "composer";
    const isExpanded = mode === "editor" ? true : (expanded ?? internalExpanded);
    const showControls = mode === "editor" || isExpanded || !isEmpty;
    const resolvedScrollVariant = resolveScrollVariant(mode, scrollVariant);
    const viewportHeightClass = editorViewportHeightClass(
      resolvedScrollVariant,
      showControls,
    );

    function setExpanded(nextExpanded: boolean) {
      onExpandedChange?.(nextExpanded);
      if (expanded === undefined) {
        setInternalExpanded(nextExpanded);
      }
    }

    interactionRef.current = { saving, onSave, onCancel };
    emptyChangeRef.current = onEmptyChange;
    markdownChangeRef.current = onMarkdownChange;
    tagTreeRef.current = tagTree ?? null;

    function updateCompletionState(
      updater: (
        current: EditorTagCompletionState | null,
      ) => EditorTagCompletionState | null,
    ) {
      setCompletion((current) => {
        const next = updater(current);
        completionRef.current = next;
        return next;
      });
    }

    function recomputeCompletion() {
      const currentEditor = editorRef.current;
      const currentTagTree = tagTreeRef.current;

      if (!currentEditor || !currentTagTree) {
        updateCompletionState(() => null);
        setCompletionPopup(null);
        return;
      }

      let shouldSyncPopup = false;

      updateCompletionState((current) => {
        const next = buildTagCompletionState(currentEditor, currentTagTree);
        if (!next) {
          return null;
        }

        shouldSyncPopup = true;
        const key = completionSessionKey(next.session);
        const selected =
          current?.key === key
            ? Math.min(current.selected, next.session.suggestions.length - 1)
            : 0;

        return {
          ...next,
          key,
          selected,
        };
      });

      if (shouldSyncPopup) {
        scheduleCompletionPopupPosition();
      } else {
        setCompletionPopup(null);
      }
    }

    function syncCompletionPopupPosition() {
      const currentEditor = editorRef.current;
      const currentCompletion = completionRef.current;
      const root = editorRootRef.current;

      if (!currentEditor || !currentCompletion || !root) {
        setCompletionPopup(null);
        return;
      }

      const nextPopup = buildTagCompletionPopupPosition(
        currentEditor,
        root,
        currentCompletion.session.suggestions.length,
      );

      setCompletionPopup((current) => {
        if (!nextPopup) {
          return null;
        }

        if (
          current &&
          current.top === nextPopup.top &&
          current.left === nextPopup.left &&
          current.maxWidth === nextPopup.maxWidth
        ) {
          return current;
        }

        return nextPopup;
      });
    }

    function scheduleCompletionPopupPosition() {
      if (completionFrameRef.current !== null) {
        return;
      }

      completionFrameRef.current = window.requestAnimationFrame(() => {
        completionFrameRef.current = null;
        syncCompletionPopupPosition();
      });
    }

    function applyAcceptedCompletion(accepted: AcceptedTagCompletion) {
      const currentEditor = editorRef.current;
      const currentCompletion = completionRef.current;
      if (!currentEditor || !currentCompletion) {
        return false;
      }

      const nextCursorPos = currentCompletion.lineFrom + accepted.cursorCol;
      const transaction = currentEditor.state.tr.insertText(
        accepted.line,
        currentCompletion.lineFrom,
        currentCompletion.lineTo,
      );
      transaction.setSelection(TextSelection.create(transaction.doc, nextCursorPos));
      currentEditor.view.dispatch(transaction.scrollIntoView());
      currentEditor.view.focus();
      return true;
    }

    function acceptSelectedCompletion(index = completionRef.current?.selected ?? 0) {
      const currentCompletion = completionRef.current;
      if (!currentCompletion) {
        return false;
      }

      const suggestion = currentCompletion.session.suggestions[index];
      if (!suggestion) {
        return false;
      }

      return applyAcceptedCompletion(
        acceptSuggestion(
          currentCompletion.currentLine,
          currentCompletion.session,
          suggestion,
        ),
      );
    }

    function syncEmptyState(nextIsEmpty: boolean) {
      setIsEmpty(nextIsEmpty);
      if (reportedEmptyRef.current === nextIsEmpty) {
        return;
      }
      reportedEmptyRef.current = nextIsEmpty;
      emptyChangeRef.current?.(nextIsEmpty);
    }

    function syncMarkdownState(nextMarkdown: string) {
      if (reportedMarkdownRef.current === nextMarkdown) {
        return;
      }

      reportedMarkdownRef.current = nextMarkdown;
      markdownChangeRef.current?.(nextMarkdown);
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
        handleKeyDown: (_view, event) => {
          if (event.isComposing || !completionRef.current) {
            return false;
          }

          if (event.key === "Tab" && !hasShortcutModifiers(event)) {
            event.preventDefault();
            updateCompletionState((current) => {
              if (!current) {
                return current;
              }

              return {
                ...current,
                selected: (current.selected + 1) % current.session.suggestions.length,
              };
            });
            return true;
          }

          if (event.key === "Enter" && !hasShortcutModifiers(event)) {
            event.preventDefault();
            return acceptSelectedCompletion();
          }

          if (event.key === " " && !hasShortcutModifiers(event)) {
            const currentCompletion = completionRef.current;
            if (!currentCompletion) {
              return false;
            }

            const accepted = acceptSpaceAfterTrailingSlash(
              currentCompletion.currentLine,
              currentCompletion.session,
            );
            if (!accepted) {
              return false;
            }

            event.preventDefault();
            return applyAcceptedCompletion(accepted);
          }

          return false;
        },
      },
      onFocus: () => {
        setHasFocus(true);
        setExpanded(true);
        recomputeCompletion();
      },
      onBlur: () => {
        setHasFocus(false);
        updateCompletionState(() => null);
        setCompletionPopup(null);
      },
      onCreate: ({ editor: created }) => {
        syncEmptyState(created.isEmpty);
        syncMarkdownState(created.isEmpty ? "" : created.getMarkdown());
        editorRef.current = created;
        recomputeCompletion();
      },
      onUpdate: ({ editor: current }) => {
        syncEmptyState(current.isEmpty);
        syncMarkdownState(current.isEmpty ? "" : current.getMarkdown());
        editorRef.current = current;
        recomputeCompletion();
      },
    });

    editorRef.current = editor;

    useEffect(() => {
      if (autoFocus && editor) {
        setExpanded(true);
        editor.commands.focus(autoFocusPosition);
      }
    }, [autoFocus, autoFocusPosition, editor]);

    useEffect(() => {
      recomputeCompletion();
    }, [editor, tagTree]);

    useEffect(() => {
      if (!editor) {
        updateCompletionState(() => null);
        setCompletionPopup(null);
        return;
      }

      const syncCompletion = () => {
        recomputeCompletion();
      };
      const clearCompletion = () => {
        updateCompletionState(() => null);
      };

      editor.on("selectionUpdate", syncCompletion);
      editor.on("focus", syncCompletion);
      editor.on("blur", clearCompletion);

      return () => {
        editor.off("selectionUpdate", syncCompletion);
        editor.off("focus", syncCompletion);
        editor.off("blur", clearCompletion);
      };
    }, [editor]);

    useEffect(() => {
      if (!completion) {
        setCompletionPopup(null);
        return;
      }

      const syncPosition = () => {
        scheduleCompletionPopupPosition();
      };
      const viewport = editorViewportRef.current;

      scheduleCompletionPopupPosition();
      viewport?.addEventListener("scroll", syncPosition, { passive: true });
      window.addEventListener("resize", syncPosition);
      window.addEventListener("scroll", syncPosition, {
        capture: true,
        passive: true,
      });
      return () => {
        viewport?.removeEventListener("scroll", syncPosition);
        window.removeEventListener("resize", syncPosition);
        window.removeEventListener("scroll", syncPosition, true);
      };
    }, [completion]);

    useEffect(() => {
      return () => {
        if (completionFrameRef.current !== null) {
          window.cancelAnimationFrame(completionFrameRef.current);
        }
      };
    }, []);

    useImperativeHandle(
      ref,
      () => ({
        getMarkdown: () => editor?.getMarkdown() ?? "",
        clear: () => {
          if (!editor) return;
          editor.commands.clearContent();
          syncEmptyState(true);
          syncMarkdownState("");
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

    const [completionWindowStart, completionWindowEnd] = completion
      ? visibleCompletionWindow(
          completion.session.suggestions.length,
          completion.selected,
        )
      : [0, 0];
    const visibleSuggestions = completion
      ? completion.session.suggestions.slice(
          completionWindowStart,
          completionWindowEnd,
        )
      : [];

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
        ref={editorRootRef}
        className={cn(
          "transition-interactive-colors relative rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4",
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
          ref={editorViewportRef}
          className={cn(
            "min-w-0 overflow-x-hidden overflow-y-auto overscroll-contain pr-1",
            viewportHeightClass,
            "[&_.tiptap]:min-h-full",
          )}
        >
          <EditorContent editor={editor} className="h-full" />
        </div>

        <AnimatePresence initial={false}>
          {completion && completionPopup ? (
            <m.div
              initial={completionPanelPreset.initial}
              animate={completionPanelPreset.animate}
              exit={completionPanelPreset.exit}
              transition={completionPanelPreset.transition}
              className="pointer-events-none absolute z-20"
              style={{
                top: completionPopup.top,
                left: completionPopup.left,
                maxWidth: completionPopup.maxWidth,
              }}
            >
              <div className="pointer-events-auto w-max max-w-[20rem] overflow-hidden rounded-[1.1rem] border border-border/80 bg-panel/96 shadow-pane backdrop-blur-sm">
                <div className="border-b border-border/70 px-3 py-2 text-[11px] font-medium uppercase tracking-[0.18em] text-muted-foreground">
                  标签补全 Enter / Tab
                </div>
                <div role="listbox" aria-label="标签补全候选" className="py-1">
                  {visibleSuggestions.map((item, index) => {
                    const absoluteIndex = completionWindowStart + index;
                    const selected = absoluteIndex === completion.selected;

                    return (
                      <button
                        key={item.fullTag}
                        type="button"
                        role="option"
                        aria-selected={selected}
                        className={cn(
                          "transition-interactive-colors flex w-full items-center justify-between gap-3 px-3 py-2 text-left text-sm",
                          selected
                            ? "bg-primary/10 text-foreground"
                            : "text-muted-foreground hover:bg-accent/60 hover:text-foreground",
                        )}
                        onMouseDown={(event) => event.preventDefault()}
                        onMouseEnter={() => {
                          updateCompletionState((current) =>
                            current
                              ? {
                                  ...current,
                                  selected: absoluteIndex,
                                }
                              : current,
                          );
                        }}
                        onClick={() => {
                          acceptSelectedCompletion(absoluteIndex);
                        }}
                      >
                        <span className="truncate">{completionItemLabel(item)}</span>
                        <span className="shrink-0 text-xs text-muted-foreground">
                          {item.itemCount}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>
            </m.div>
          ) : null}
        </AnimatePresence>

        <AnimatePresence initial={false}>
          {showControls ? (
            <m.div
              initial={collapsePreset.initial}
              animate={collapsePreset.animate}
              exit={collapsePreset.exit}
              transition={collapsePreset.transition}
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
            </m.div>
          ) : null}
        </AnimatePresence>
      </div>
    );
  },
);

MarkdownEditor.displayName = "MarkdownEditor";
