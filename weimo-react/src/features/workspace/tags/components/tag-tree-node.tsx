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
import { TagRenameOverlay } from "@/features/workspace/tags/components/tag-rename-overlay";
import { containsTagInTree, resolveTagLabel } from "@/features/workspace/tags/lib/tag-tree";
import { TagRow } from "@/features/workspace/tags/components/tag-row";

interface TagTreeNodeProps {
  node: TagTree;
  depth?: number;
  onSelectTag?: () => void;
  activeRenameTag: string;
  renameDraft: string;
  renameError: string;
  renameSaving: boolean;
  renameSaveDisabled: boolean;
  onStartRename: (node: TagTree) => void;
  onCloseRename: () => void;
  onRenameDraftChange: (value: string) => void;
  onRenameSubmit: (newTag: string) => void;
}

export function TagTreeNodeItem({
  node,
  depth = 0,
  onSelectTag,
  activeRenameTag,
  renameDraft,
  renameError,
  renameSaving,
  renameSaveDisabled,
  onStartRename,
  onCloseRename,
  onRenameDraftChange,
  onRenameSubmit,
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
  const forcedExpanded = hasChildren && containsTagInTree(node, selectedTag);
  const isExpanded = expanded || forcedExpanded;
  const isRenameOpen = activeRenameTag === node.tag;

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
          onSelectTag?.();
        }}
        trailingAction={
          <TagRenameOverlay
            anchor={
              <div className="flex items-center">
                <DropdownMenu open={menuOpen} onOpenChange={setMenuOpen} modal={false}>
                  <DropdownMenuTrigger asChild>
                    <Button
                      ref={menuTriggerRef}
                      type="button"
                      size="icon"
                      variant="ghost"
                      className={smallIconButtonVariants()}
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
              </div>
            }
            open={isRenameOpen}
            oldTag={node.tag}
            draft={renameDraft}
            error={renameError}
            saving={renameSaving}
            saveDisabled={renameSaveDisabled}
            onOpenChange={(open) => {
              if (!open) {
                onCloseRename();
              }
            }}
            onDraftChange={onRenameDraftChange}
            onSubmit={onRenameSubmit}
          />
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
                  activeRenameTag={activeRenameTag}
                  renameDraft={renameDraft}
                  renameError={renameError}
                  renameSaving={renameSaving}
                  renameSaveDisabled={renameSaveDisabled}
                  onStartRename={onStartRename}
                  onCloseRename={onCloseRename}
                  onRenameDraftChange={onRenameDraftChange}
                  onRenameSubmit={onRenameSubmit}
                />
              ))}
            </div>
          </m.div>
        ) : null}
      </AnimatePresence>
    </div>
  );
}
