"use client";

import type { Editor } from "@tiptap/core";
import { Bold, Italic, List, ListOrdered, Quote } from "lucide-react";

import { Button } from "@/shared/ui/button";

export interface EditorFormatToolbarButtonsProps {
  editor: Editor;
  toolbarState: {
    bold: boolean;
    italic: boolean;
    bulletList: boolean;
    orderedList: boolean;
    blockquote: boolean;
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
      aria-label="编辑器格式"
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
        variant={toolbarState?.bulletList ? "secondary" : "ghost"}
        type="button"
        className="h-8 w-8"
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => editor.chain().focus().toggleBulletList().run()}
        title="无序列表"
      >
        <List className="h-4 w-4" />
      </Button>
      <Button
        size="icon"
        variant={toolbarState?.orderedList ? "secondary" : "ghost"}
        type="button"
        className="h-8 w-8"
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => editor.chain().focus().toggleOrderedList().run()}
        title="有序列表"
      >
        <ListOrdered className="h-4 w-4" />
      </Button>
      <Button
        size="icon"
        variant={toolbarState?.blockquote ? "secondary" : "ghost"}
        type="button"
        className="h-8 w-8"
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => editor.chain().focus().toggleBlockquote().run()}
        title="引用"
      >
        <Quote className="h-4 w-4" />
      </Button>
    </div>
  );
}
