"use client";

import type { ReactNode, RefObject } from "react";
import { AnimatePresence, m } from "framer-motion";
import type { Editor } from "@tiptap/core";
import { EditorContent } from "@tiptap/react";

import { collapsePreset } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

interface EditorShellProps {
  editor: Editor;
  editorRootRef: RefObject<HTMLDivElement | null>;
  editorViewportRef: RefObject<HTMLDivElement | null>;
  hasFocus: boolean;
  showControls: boolean;
  viewportHeightClass: string;
  className?: string;
  bubbleMenu?: ReactNode;
  completion?: ReactNode;
  controls?: ReactNode;
}

export function EditorShell({
  editor,
  editorRootRef,
  editorViewportRef,
  hasFocus,
  showControls,
  viewportHeightClass,
  className,
  bubbleMenu,
  completion,
  controls,
}: EditorShellProps) {
  return (
    <div
      ref={editorRootRef}
      className={cn(
        "transition-interactive-colors relative rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4",
        (hasFocus || showControls) && "border-primary/30 bg-panel-soft/78",
        className,
      )}
    >
      {bubbleMenu}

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

      {completion}

      <AnimatePresence initial={false}>
        {showControls ? (
          <m.div
            initial={collapsePreset.initial}
            animate={collapsePreset.animate}
            exit={collapsePreset.exit}
            transition={collapsePreset.transition}
            className="overflow-hidden"
          >
            {controls}
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}
