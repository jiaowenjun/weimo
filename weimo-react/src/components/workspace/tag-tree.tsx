"use client";

import { useState } from "react";
import { ChevronDown, ChevronRight, Hash } from "lucide-react";

import { Skeleton } from "@/components/ui/skeleton";
import { useTagTreeQuery } from "@/hooks/use-weimo-data";
import type { TagTree as TagTreeNode } from "@/lib/types";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui-store";

function TagNode({ node, depth = 0 }: { node: TagTreeNode; depth?: number }) {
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
          "flex items-center gap-1 rounded-2xl px-2 py-1.5 text-sm transition-colors",
          isSelected ? "bg-primary/10 text-primary" : "text-muted-foreground hover:bg-accent hover:text-foreground",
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
          onClick={() => setSelectedTag(node.tag)}
        >
          {label}
        </button>
      </div>

      {expanded ? node.children.map((child) => <TagNode key={child.tag} node={child} depth={depth + 1} />) : null}
    </div>
  );
}

export function TagTree() {
  const { data, isLoading } = useTagTreeQuery();
  const selectedTag = useUiStore((state) => state.selectedTag);
  const setSelectedTag = useUiStore((state) => state.setSelectedTag);

  return (
    <section className="rounded-[2rem] border border-border/70 bg-panel-soft px-4 py-4 shadow-soft">
      <div className="mb-4 flex items-center justify-between gap-3">
        <div>
          <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
            Tag Tree
          </p>
          <h2 className="mt-1 text-lg font-semibold tracking-[-0.02em]">筛选上下文</h2>
        </div>
        <button
          type="button"
          onClick={() => setSelectedTag("")}
          className={cn(
            "rounded-full px-3 py-1.5 text-xs transition-colors",
            selectedTag === ""
              ? "bg-primary text-primary-foreground"
              : "border border-border/70 text-muted-foreground hover:bg-accent hover:text-foreground",
          )}
        >
          全部笔记
        </button>
      </div>

      {isLoading ? (
        <div className="space-y-2">
          <Skeleton className="h-8 rounded-full" />
          <Skeleton className="h-8 rounded-full" />
          <Skeleton className="h-8 rounded-full" />
          <Skeleton className="h-8 rounded-full" />
        </div>
      ) : null}

      {!isLoading && data ? (
        <div className="space-y-1">
          {data.children.map((node) => (
            <TagNode key={node.tag} node={node} />
          ))}
        </div>
      ) : null}
    </section>
  );
}
