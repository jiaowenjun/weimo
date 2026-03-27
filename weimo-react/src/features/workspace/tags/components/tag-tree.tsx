"use client";

import { useEffect, useState } from "react";
import { AnimatePresence, m } from "framer-motion";
import { ChevronRight, Hash } from "lucide-react";

import { Skeleton } from "@/components/ui/skeleton";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import type { TagTree as TagTreeNode } from "@/features/workspace/model/workspace.types";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { collapsePreset, motionTransition } from "@/lib/motion";
import { cn } from "@/lib/utils";

function containsSelectedTag(node: TagTreeNode, selectedTag: string): boolean {
  if (!selectedTag) {
    return false;
  }

  if (node.tag === selectedTag) {
    return true;
  }

  return node.children.some((child) => containsSelectedTag(child, selectedTag));
}

function TagNode({
  node,
  depth = 0,
  onSelectTag,
}: {
  node: TagTreeNode;
  depth?: number;
  onSelectTag?: () => void;
}) {
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const hasChildren = node.children.length > 0;
  const [expanded, setExpanded] = useState(() =>
    hasChildren ? containsSelectedTag(node, selectedTag) : false,
  );

  const label = node.tag.split("/").at(-1) || node.tag || "未命名";
  const isSelected = selectedTag === node.tag;

  useEffect(() => {
    if (hasChildren && containsSelectedTag(node, selectedTag)) {
      setExpanded(true);
    }
  }, [hasChildren, node, selectedTag]);

  return (
    <div className="min-w-0 space-y-0.5">
      <div
        className={cn(
          "transition-interactive-colors flex min-w-0 items-center gap-1 rounded-[1rem] px-2 py-1 text-sm",
          isSelected
            ? "bg-background text-foreground"
            : "text-muted-foreground hover:bg-background/70 hover:text-foreground",
        )}
        style={{ paddingLeft: `${depth * 14 + 8}px` }}
      >
        {hasChildren ? (
          <button
            type="button"
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full hover:bg-black/5 dark:hover:bg-white/5"
            onClick={() => setExpanded((current: boolean) => !current)}
            aria-label={expanded ? `收起标签 ${label}` : `展开标签 ${label}`}
            aria-expanded={expanded}
          >
            <m.span
              animate={{ rotate: expanded ? 90 : 0 }}
              transition={motionTransition.micro}
              className="flex items-center justify-center"
            >
              <ChevronRight className="h-4 w-4" />
            </m.span>
          </button>
        ) : (
          <span className="flex h-7 w-7 shrink-0 items-center justify-center text-muted-foreground">
            <Hash className="h-3.5 w-3.5" />
          </span>
        )}
        <button
          type="button"
          className="min-w-0 flex-1 truncate text-left"
          onClick={() => {
            setSelectedTag(node.tag);
            onSelectTag?.();
          }}
        >
          {label}
        </button>
      </div>

      <AnimatePresence initial={false}>
        {expanded ? (
          <m.div
            key={`${node.tag}-children`}
            initial={collapsePreset.initial}
            animate={collapsePreset.animate}
            exit={collapsePreset.exit}
            transition={collapsePreset.transition}
            className="min-w-0 overflow-hidden"
          >
            <div className="min-w-0 space-y-0.5">
              {node.children.map((child) => (
                <TagNode
                  key={child.tag}
                  node={child}
                  depth={depth + 1}
                  onSelectTag={onSelectTag}
                />
              ))}
            </div>
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}

export function TagTree({ onSelectTag }: { onSelectTag?: () => void }) {
  const { data, isLoading } = useTagTreeQuery();

  return (
    <section className="min-w-0">
      {isLoading ? (
        <div className="space-y-2">
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
        </div>
      ) : null}

      {!isLoading && data ? (
        <div className="min-w-0 space-y-0.5">
          {data.children.map((node) => (
            <TagNode key={node.tag} node={node} onSelectTag={onSelectTag} />
          ))}
        </div>
      ) : null}
    </section>
  );
}
