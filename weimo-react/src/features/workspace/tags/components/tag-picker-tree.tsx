"use client";

import { useMemo, useState } from "react";
import { AnimatePresence, m } from "framer-motion";

import { Skeleton } from "@/shared/ui/skeleton";
import type { TagTree as TagTreeNode } from "@/features/workspace/model/workspace.types";
import { TagRow } from "@/features/workspace/tags/components/tag-row";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import { collapsePreset } from "@/shared/motion/presets";
import { flattenTagTree, resolveTagLabel } from "@/features/workspace/tags/lib/tag-tree";

export type TagPickerViewMode = "list" | "tree";

export interface TagPickerTreeProps {
  onPickTag: (tag: string) => void;
  /** Tags that cannot be selected (e.g. already on memo when adding). */
  excludeTags?: string[];
  viewMode?: TagPickerViewMode;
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

  const label = resolveTagLabel(node);
  const excluded = excludeSet.has(node.tag);

  return (
    <div className="min-w-0 space-y-0.5">
      <TagRow
        label={label}
        depth={depth}
        state={excluded ? "disabled" : "default"}
        hasChildren={hasChildren}
        expanded={expanded}
        onToggle={() => setExpanded((current) => !current)}
        onSelect={() => {
          if (!excluded) {
            onPickTag(node.tag);
          }
        }}
      />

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
    () => (data ? flattenTagTree(data.children) : []),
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
              <TagRow
                key={node.tag}
                label={node.tag}
                state={excluded ? "disabled" : "default"}
                hasChildren={false}
                onSelect={() => {
                  if (!excluded) {
                    onPickTag(node.tag);
                  }
                }}
              />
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
