"use client";

import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Bold, Check, Code, Eye, EyeOff, Italic, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { MarkdownPreview } from "@/components/workspace/markdown-preview";
import { cn } from "@/lib/utils";

interface MarkdownEditorProps {
  value: string;
  onChange: (value: string) => void;
  onSave: () => void;
  onCancel?: () => void;
  placeholder?: string;
  autoFocus?: boolean;
  saving?: boolean;
  className?: string;
  mode?: "composer" | "editor";
  expanded?: boolean;
  onExpandedChange?: (expanded: boolean) => void;
  previewMode?: "toggle" | "hidden";
  saveLabel?: string;
}

export function MarkdownEditor({
  value,
  onChange,
  onSave,
  onCancel,
  placeholder,
  autoFocus = false,
  saving = false,
  className,
  mode = "editor",
  expanded,
  onExpandedChange,
  previewMode = "toggle",
  saveLabel = "保存",
}: MarkdownEditorProps) {
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const [hasFocus, setHasFocus] = useState(autoFocus);
  const [showPreview, setShowPreview] = useState(false);
  const [internalExpanded, setInternalExpanded] = useState(autoFocus);
  const isComposer = mode === "composer";
  const isExpanded = mode === "editor" ? true : expanded ?? internalExpanded;
  const showControls = mode === "editor" || isExpanded || value.trim().length > 0;

  function setExpanded(nextExpanded: boolean) {
    onExpandedChange?.(nextExpanded);
    if (expanded === undefined) {
      setInternalExpanded(nextExpanded);
    }
  }

  useEffect(() => {
    if (autoFocus) {
      setExpanded(true);
      textareaRef.current?.focus();
    }
  }, [autoFocus]);

  useEffect(() => {
    const textarea = textareaRef.current;
    if (!textarea) return;

    if (!isComposer) {
      textarea.style.height = "";
      textarea.style.overflowY = "";
      return;
    }

    textarea.style.height = "0px";
    const nextHeight = Math.min(Math.max(textarea.scrollHeight, 44), showControls ? 160 : 72);
    textarea.style.height = `${nextHeight}px`;
    textarea.style.overflowY = textarea.scrollHeight > nextHeight ? "auto" : "hidden";
  }, [value, isComposer, showControls]);

  function wrapSelection(wrapper: string) {
    const textarea = textareaRef.current;
    if (!textarea) return;

    const start = textarea.selectionStart;
    const end = textarea.selectionEnd;
    const selectedText = value.slice(start, end) || "文本";
    const nextValue = `${value.slice(0, start)}${wrapper}${selectedText}${wrapper}${value.slice(end)}`;

    onChange(nextValue);

    requestAnimationFrame(() => {
      textarea.focus();
      textarea.setSelectionRange(
        start + wrapper.length,
        start + wrapper.length + selectedText.length,
      );
    });
  }

  function handleKeyDown(event: React.KeyboardEvent<HTMLTextAreaElement>) {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "b") {
      event.preventDefault();
      wrapSelection("**");
      return;
    }

    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "i") {
      event.preventDefault();
      wrapSelection("*");
      return;
    }

    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "e") {
      event.preventDefault();
      wrapSelection("`");
      return;
    }

    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      if (!saving) onSave();
      return;
    }

    if (event.key === "Escape" && onCancel) {
      event.preventDefault();
      onCancel();
    }
  }

  return (
    <div
      className={cn(
        "rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4 transition-colors",
        (hasFocus || showControls) && "border-primary/30 bg-panel-soft/78",
        className,
      )}
    >
      <Textarea
        ref={textareaRef}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onFocus={() => {
          setHasFocus(true);
          setExpanded(true);
        }}
        onBlur={() => setHasFocus(false)}
        onKeyDown={handleKeyDown}
        placeholder={placeholder}
        className={cn(
          "resize-none border-none px-1 py-1 shadow-none placeholder:text-muted-foreground/90",
          isComposer ? "min-h-0" : showControls ? "min-h-[220px]" : "min-h-[128px]",
        )}
      />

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
                    variant="ghost"
                    type="button"
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => wrapSelection("**")}
                    title="粗体 (⌘B / Ctrl+B)"
                  >
                    <Bold />
                  </Button>
                  <Button
                    size="icon"
                    variant="ghost"
                    type="button"
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => wrapSelection("*")}
                    title="斜体 (⌘I / Ctrl+I)"
                  >
                    <Italic />
                  </Button>
                  <Button
                    size="icon"
                    variant="ghost"
                    type="button"
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => wrapSelection("`")}
                    title="行内代码 (⌘E / Ctrl+E)"
                  >
                    <Code />
                  </Button>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                  {previewMode === "toggle" ? (
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      onMouseDown={(event) => event.preventDefault()}
                      onClick={() => setShowPreview((current) => !current)}
                    >
                      {showPreview ? <EyeOff /> : <Eye />}
                      {showPreview ? "隐藏预览" : "显示预览"}
                    </Button>
                  ) : null}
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
                    onClick={onSave}
                    disabled={saving}
                  >
                    <Check />
                    {saving ? "保存中…" : saveLabel}
                  </Button>
                </div>
              </div>

              {previewMode === "toggle" ? (
                <AnimatePresence initial={false}>
                  {showPreview ? (
                    <motion.div
                      initial={{ opacity: 0, y: -8 }}
                      animate={{ opacity: 1, y: 0 }}
                      exit={{ opacity: 0, y: -6 }}
                      transition={{ duration: 0.18, ease: "easeOut" }}
                      className="rounded-[1.25rem] border border-border/70 bg-background/72 px-4 py-4"
                    >
                      <p className="mb-3 text-xs uppercase tracking-[0.28em] text-muted-foreground">
                        Preview
                      </p>
                      {value.trim() ? (
                        <MarkdownPreview content={value} />
                      ) : (
                        <p className="text-sm leading-7 text-muted-foreground">
                          输入 Markdown 后，这里会显示当前预览。
                        </p>
                      )}
                    </motion.div>
                  ) : null}
                </AnimatePresence>
              ) : null}
            </div>
          </motion.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}
