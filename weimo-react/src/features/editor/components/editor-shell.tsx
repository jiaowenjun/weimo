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
  /** Inserted after completion, before the animated controls block. */
  footerBeforeControls?: ReactNode;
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
  footerBeforeControls,
  controls,
}: EditorShellProps) {
  return (
    <div
      ref={editorRootRef}
      className={cn(
        "transition-interactive-colors relative flex min-h-0 flex-col rounded-[1.5rem] border border-border/70 bg-panel-soft/68 px-4 py-4",
        (hasFocus || showControls) && "border-primary/30 bg-panel-soft/78",
        className,
      )}
    >
      {bubbleMenu}

      <div
        ref={editorViewportRef}
        className={cn(
          "min-h-0 min-w-0 flex-1 overflow-x-hidden overflow-y-auto overscroll-contain pr-1 transition-[min-height] duration-200 ease-out",
          viewportHeightClass,
          "[&_.tiptap]:min-h-full",
        )}
      >
        <EditorContent editor={editor} className="h-full" />
      </div>

      {completion}

      {footerBeforeControls}

      <AnimatePresence initial={false}>
        {showControls ? (
          <m.div
            initial={collapsePreset.initial}
            animate={collapsePreset.animate}
            exit={collapsePreset.exit}
            transition={collapsePreset.transition}
            className="shrink-0 overflow-hidden"
          >
            {controls}
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}
