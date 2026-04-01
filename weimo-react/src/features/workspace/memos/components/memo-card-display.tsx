"use client";

import { MoreVertical } from "lucide-react";

import { MarkdownPreview } from "@/features/editor/components/markdown-preview";
import { MemoTagBar } from "@/features/workspace/memos/components/memo-tag-bar";
import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import {
  ResponsiveActionMenu,
  type ActionMenuItem,
} from "@/shared/ui/responsive-action-menu";

interface MemoCardDisplayProps {
  timestamp: string;
  content: string;
  tags: string[];
  menuItems: ActionMenuItem[];
  useOverlayEditor: boolean;
  onOpenEdit: () => void;
  onTagClick: (tag: string) => void;
}

export function MemoCardDisplay({
  timestamp,
  content,
  tags,
  menuItems,
  useOverlayEditor,
  onOpenEdit,
  onTagClick,
}: MemoCardDisplayProps) {
  return (
    <article
      className="group content-auto-card transition-interactive-colors w-full max-w-full min-w-0 overflow-hidden rounded-[1.5rem] border border-border/60 bg-background/72 px-4 py-4 hover:bg-background/94 focus-within:bg-background/94 lg:px-5"
      onDoubleClick={!useOverlayEditor ? onOpenEdit : undefined}
    >
      <div className="flex min-h-8 items-center justify-between gap-3 text-xs text-muted-foreground">
        <span>{timestamp}</span>
        <ResponsiveActionMenu
          items={menuItems}
          trigger={
            <Button
              size="icon"
              variant="ghost"
              aria-label="更多操作"
              className={smallIconButtonVariants({ visibility: "reveal" })}
            >
              <MoreVertical />
            </Button>
          }
        />
      </div>

      <div className="mt-3">
        <MarkdownPreview content={content} />
      </div>

      <MemoTagBar tags={tags} onTagClick={onTagClick} />
    </article>
  );
}
