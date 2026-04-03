"use client";

import type { Editor } from "@tiptap/core";
import { Bold, Code, Italic } from "lucide-react";

import { Button } from "@/shared/ui/button";

export interface EditorFormatToolbarButtonsProps {
  editor: Editor;
  toolbarState: {
    bold: boolean;
    italic: boolean;
    code: boolean;
  } | null;
  className?: string;
}

export function EditorFormatToolbarButtons({
  editor,
  toolbarState,
  className,
}: EditorFormatToolbarButtonsProps) {
  return (
    <div
      className={className}
      role="group"
      aria-label="文本格式"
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
    </div>
  );
}
