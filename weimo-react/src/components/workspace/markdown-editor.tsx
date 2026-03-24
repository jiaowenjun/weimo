"use client";

import { useEffect, useRef, useState } from "react";
import { Bold, Check, Code, Italic, X } from "lucide-react";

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
}: MarkdownEditorProps) {
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const [hasFocus, setHasFocus] = useState(autoFocus);

  useEffect(() => {
    if (autoFocus) {
      textareaRef.current?.focus();
    }
  }, [autoFocus]);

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
      textarea.setSelectionRange(start + wrapper.length, start + wrapper.length + selectedText.length);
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
        "rounded-[1.75rem] border border-border/70 bg-panel-soft/60 p-4 transition-colors",
        hasFocus && "border-primary/40 shadow-soft",
        className,
      )}
    >
      <div className="grid gap-4 xl:grid-cols-[1.05fr_0.95fr]">
        <div className="space-y-3">
          <Textarea
            ref={textareaRef}
            value={value}
            onChange={(event) => onChange(event.target.value)}
            onFocus={() => setHasFocus(true)}
            onBlur={() => setHasFocus(false)}
            onKeyDown={handleKeyDown}
            placeholder={placeholder}
            className="min-h-[220px] resize-y border-none bg-panel shadow-none"
          />

          <div
            className={cn(
              "flex flex-wrap items-center justify-between gap-3 rounded-full border border-border/70 bg-panel px-3 py-2 transition-opacity",
              hasFocus || value ? "opacity-100" : "opacity-70",
            )}
          >
            <div className="flex flex-wrap items-center gap-2">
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

            <div className="flex items-center gap-2">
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
                {saving ? "保存中…" : "保存"}
              </Button>
            </div>
          </div>
        </div>

        <div className="rounded-[1.5rem] border border-border/70 bg-panel px-5 py-4">
          <p className="mb-3 text-xs uppercase tracking-[0.28em] text-muted-foreground">
            Preview
          </p>
          {value.trim() ? (
            <MarkdownPreview content={value} />
          ) : (
            <p className="text-sm leading-7 text-muted-foreground">
              在左侧输入 Markdown，右侧会实时预览内容。文末用 `#标签` 形式输入标签即可。
            </p>
          )}
        </div>
      </div>
    </div>
  );
}
