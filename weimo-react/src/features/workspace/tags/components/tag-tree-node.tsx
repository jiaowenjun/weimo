"use client";

import { useRef, useState } from "react";
import { AnimatePresence, m } from "framer-motion";
import { MoreHorizontal, Pencil } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/shared/ui/dropdown-menu";
import type { TagTree } from "@/features/workspace/model/workspace.types";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { collapsePreset } from "@/shared/motion/presets";
import { containsTagInTree, resolveTagLabel } from "@/features/workspace/tags/lib/tag-tree";
import {
  tagInlineControlClassName,
  tagInlineControlOnPrimaryClassName,
} from "@/features/workspace/tags/components/tag-item-styles";
import { TagRow } from "@/features/workspace/tags/components/tag-row";
import { cn } from "@/infra/utils/cn";

interface TagTreeNodeProps {
  node: TagTree;
  depth?: number;
  onSelectTag?: () => void;
  onStartRename: (node: TagTree) => void;
}

export function TagTreeNodeItem({
  node,
  depth = 0,
  onSelectTag,
  onStartRename,
}: TagTreeNodeProps) {
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const hasChildren = node.children.length > 0;
  const menuTriggerRef = useRef<HTMLButtonElement>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const [expanded, setExpanded] = useState(() =>
    hasChildren ? containsTagInTree(node, selectedTag) : false,
  );

  const label = resolveTagLabel(node);
  const isSelected = selectedTag === node.tag;
  const forcedExpanded =
    hasChildren &&
    node.children.some((child) => containsTagInTree(child, selectedTag));
  const isExpanded = expanded || forcedExpanded;

  return (
    <div className="min-w-0 space-y-0.5">
      <TagRow
        label={label}
        depth={depth}
        state={isSelected ? "selected" : "default"}
        hasChildren={hasChildren}
        expanded={isExpanded}
        onToggle={() => setExpanded((current) => !current)}
        onSelect={() => {
          setSelectedTag(node.tag);
          if (hasChildren && !isExpanded) {
            setExpanded(true);
          }
          onSelectTag?.();
        }}
        trailingAction={
          <DropdownMenu open={menuOpen} onOpenChange={setMenuOpen} modal={false}>
            <DropdownMenuTrigger asChild>
              <Button
                ref={menuTriggerRef}
                type="button"
                size="icon"
                variant="ghost"
                className={cn(
                  smallIconButtonVariants(),
                  isSelected
                    ? tagInlineControlOnPrimaryClassName
                    : tagInlineControlClassName,
                )}
                aria-label={`打开标签 ${label} 的菜单`}
                onClick={(event) => event.stopPropagation()}
              >
                <MoreHorizontal className="h-4 w-4" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent
              align="end"
              className="w-44"
              onCloseAutoFocus={(event) => {
                event.preventDefault();
                menuTriggerRef.current?.focus({ preventScroll: true });
              }}
            >
              <DropdownMenuItem
                onClick={(event) => {
                  event.stopPropagation();
                  setMenuOpen(false);
                  onStartRename(node);
                }}
              >
                <Pencil />
                编辑名称
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        }
      />

      <AnimatePresence initial={false}>
        {isExpanded ? (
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
                <TagTreeNodeItem
                  key={child.tag}
                  node={child}
                  depth={depth + 1}
                  onSelectTag={onSelectTag}
                  onStartRename={onStartRename}
                />
              ))}
            </div>
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}
