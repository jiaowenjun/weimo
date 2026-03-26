"use client";

import { useState } from "react";
import { ChevronDown, ChevronRight, Hash } from "lucide-react";

import { Skeleton } from "@/components/ui/skeleton";
import { useTagTreeQuery } from "@/hooks/use-weimo-data";
import type { TagTree as TagTreeNode } from "@/lib/types";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui-store";

function TagNode({
  node,
  depth = 0,
  onSelectTag,
}: {
  node: TagTreeNode;
  depth?: number;
  onSelectTag?: () => void;
}) {
  const selectedTag = useUiStore((state) => state.selectedTag);
  const setSelectedTag = useUiStore((state) => state.setSelectedTag);
  const [expanded, setExpanded] = useState(true);

  const label = node.tag.split("/").at(-1) || node.tag || "未命名";
  const isSelected = selectedTag === node.tag;
  const hasChildren = node.children.length > 0;

  return (
    <div className="space-y-1">
      <div
        className={cn(
          "flex items-center gap-1 rounded-[1rem] px-2 py-1.5 text-sm transition-colors",
          isSelected
            ? "bg-background text-foreground"
            : "text-muted-foreground hover:bg-background/70 hover:text-foreground",
        )}
        style={{ paddingLeft: `${depth * 14 + 8}px` }}
      >
        <button
          type="button"
          className="flex h-7 w-7 items-center justify-center rounded-full hover:bg-black/5 dark:hover:bg-white/5"
          onClick={() => {
            if (hasChildren) setExpanded((current) => !current);
          }}
        >
          {hasChildren ? (
            expanded ? <ChevronDown className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />
          ) : (
            <Hash className="h-3.5 w-3.5" />
          )}
        </button>
        <button
          type="button"
          className="flex-1 truncate text-left"
          onClick={() => {
            setSelectedTag(node.tag);
            onSelectTag?.();
          }}
        >
          {label}
        </button>
      </div>

      {expanded
        ? node.children.map((child) => (
            <TagNode
              key={child.tag}
              node={child}
              depth={depth + 1}
              onSelectTag={onSelectTag}
            />
          ))
        : null}
    </div>
  );
}

export function TagTree({ onSelectTag }: { onSelectTag?: () => void }) {
  const { data, isLoading } = useTagTreeQuery();

  return (
    <section>
      {isLoading ? (
        <div className="space-y-2">
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
        </div>
      ) : null}

      {!isLoading && data ? (
        <div className="space-y-1">
          {data.children.map((node) => (
            <TagNode key={node.tag} node={node} onSelectTag={onSelectTag} />
          ))}
        </div>
      ) : null}
    </section>
  );
}
