"use client";

import { useMemo, useState } from "react";
import { AnimatePresence, m } from "framer-motion";
import { ChevronRight, Hash } from "lucide-react";

import { Skeleton } from "@/shared/ui/skeleton";
import type { TagTree as TagTreeNode } from "@/features/workspace/model/workspace.types";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import { collapsePreset, motionTransition } from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

export type TagPickerViewMode = "list" | "tree";

export interface TagPickerTreeProps {
  onPickTag: (tag: string) => void;
  /** Tags that cannot be selected (e.g. already on memo when adding). */
  excludeTags?: string[];
  viewMode?: TagPickerViewMode;
}

function flattenTree(nodes: TagTreeNode[]): TagTreeNode[] {
  const result: TagTreeNode[] = [];
  for (const node of nodes) {
    result.push(node);
    if (node.children.length > 0) {
      result.push(...flattenTree(node.children));
    }
  }
  return result;
}

function TagPickerNode({
  node,
  depth = 0,
  onPickTag,
  excludeSet,
}: {
  node: TagTreeNode;
  depth?: number;
  onPickTag: (tag: string) => void;
  excludeSet: ReadonlySet<string>;
}) {
  const hasChildren = node.children.length > 0;
  const [expanded, setExpanded] = useState(false);

  const label = node.label || node.tag.split("/").at(-1) || node.tag || "未命名";
  const excluded = excludeSet.has(node.tag);

  return (
    <div className="min-w-0 space-y-0.5">
      <div
        className={cn(
          "transition-interactive-colors group flex min-w-0 items-center gap-1 rounded-[1rem] px-2 py-1 text-sm",
          excluded
            ? "cursor-not-allowed text-muted-foreground/50"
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
          disabled={excluded}
          className="min-w-0 flex-1 truncate text-left disabled:pointer-events-none"
          onClick={() => {
            if (!excluded) {
              onPickTag(node.tag);
            }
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
                <TagPickerNode
                  key={child.tag}
                  node={child}
                  depth={depth + 1}
                  onPickTag={onPickTag}
                  excludeSet={excludeSet}
                />
              ))}
            </div>
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}

export function TagPickerTree({
  onPickTag,
  excludeTags = [],
  viewMode = "list",
}: TagPickerTreeProps) {
  const { data, isLoading } = useTagTreeQuery();
  const excludeSet = new Set(excludeTags);

  const flatNodes = useMemo(
    () => (data ? flattenTree(data.children) : []),
    [data],
  );

  return (
    <section className="min-w-0 pr-1">
      {isLoading ? (
        <div className="space-y-2">
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
        </div>
      ) : null}

      {!isLoading && data && viewMode === "tree" ? (
        <div className="min-w-0 space-y-0.5">
          {data.children.map((node) => (
            <TagPickerNode
              key={node.tag}
              node={node}
              onPickTag={onPickTag}
              excludeSet={excludeSet}
            />
          ))}
        </div>
      ) : null}

      {!isLoading && data && viewMode === "list" ? (
        <div className="min-w-0 space-y-0.5">
          {flatNodes.map((node) => {
            const excluded = excludeSet.has(node.tag);
            return (
              <div
                key={node.tag}
                className={cn(
                  "transition-interactive-colors flex min-w-0 items-center gap-1 rounded-[1rem] px-2 py-1 text-sm",
                  excluded
                    ? "cursor-not-allowed text-muted-foreground/50"
                    : "text-muted-foreground hover:bg-background/70 hover:text-foreground",
                )}
                style={{ paddingLeft: "8px" }}
              >
                <span className="flex h-7 w-7 shrink-0 items-center justify-center text-muted-foreground">
                  <Hash className="h-3.5 w-3.5" />
                </span>
                <button
                  type="button"
                  disabled={excluded}
                  className="min-w-0 flex-1 truncate text-left disabled:pointer-events-none"
                  onClick={() => {
                    if (!excluded) onPickTag(node.tag);
                  }}
                >
                  {node.tag}
                </button>
              </div>
            );
          })}
        </div>
      ) : null}

      {!isLoading && !data ? (
        <p className="px-2 py-3 text-sm text-muted-foreground">暂无标签</p>
      ) : null}
    </section>
  );
}
