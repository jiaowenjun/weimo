"use client";

import { type Editor } from "@tiptap/core";
import { BubbleMenu } from "@tiptap/react/menus";
import { Bold, Code, Italic } from "lucide-react";

import { Button } from "@/components/ui/button";

interface EditorBubbleMenuProps {
  editor: Editor;
  toolbarState: {
    bold: boolean;
    italic: boolean;
    code: boolean;
  } | null;
}

export function EditorBubbleMenu({
  editor,
  toolbarState,
}: EditorBubbleMenuProps) {
  return (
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
  );
}
