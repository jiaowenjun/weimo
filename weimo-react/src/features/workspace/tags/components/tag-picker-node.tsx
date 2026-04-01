"use client";

import { useState } from "react";
import { AnimatePresence, m } from "framer-motion";

import type { TagTree } from "@/features/workspace/model/workspace.types";
import { TagRow } from "@/features/workspace/tags/components/tag-row";
import { collapsePreset } from "@/shared/motion/presets";
import { resolveTagLabel } from "@/features/workspace/tags/lib/tag-tree";

interface TagPickerNodeProps {
  node: TagTree;
  depth?: number;
  excludeSet: ReadonlySet<string>;
  onPickTag: (tag: string) => void;
}

export function TagPickerNode({
  node,
  depth = 0,
  excludeSet,
  onPickTag,
}: TagPickerNodeProps) {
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
                  excludeSet={excludeSet}
                  onPickTag={onPickTag}
                />
              ))}
            </div>
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}
