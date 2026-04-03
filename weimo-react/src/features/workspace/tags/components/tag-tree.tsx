"use client";

import { useMemo, useState } from "react";
import { toast } from "sonner";

import { Skeleton } from "@/shared/ui/skeleton";
import type { TagTree as TagTreeNode } from "@/features/workspace/model/workspace.types";
import { TagPickerDialog } from "@/features/workspace/tags/components/tag-picker-dialog";
import { TagTreeNodeItem } from "@/features/workspace/tags/components/tag-tree-node";
import { useRenameTagMutation } from "@/features/workspace/tags/query/use-rename-tag-mutation";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import { toUserMessage } from "@/infra/utils/error";

interface RenameDialogState {
  oldTag: string;
  draft: string;
  fieldError: string;
}

export function TagTree({ onSelectTag }: { onSelectTag?: () => void }) {
  const { data, isLoading } = useTagTreeQuery();
  const renameTagMutation = useRenameTagMutation();
  const [renameState, setRenameState] = useState<RenameDialogState | null>(null);

  const trimmedRenameDraft = renameState?.draft.trim() ?? "";
  const renameUnchanged = useMemo(
    () => trimmedRenameDraft === renameState?.oldTag,
    [renameState?.oldTag, trimmedRenameDraft],
  );
  const validationError =
    renameState && trimmedRenameDraft.length === 0 ? "请输入标签名称" : "";
  const dialogError = renameState?.fieldError || validationError;
  const saveDisabled =
    !renameState ||
    trimmedRenameDraft.length === 0 ||
    renameUnchanged ||
    renameTagMutation.isPending;

  function handleStartRename(node: TagTreeNode) {
    setRenameState({
      oldTag: node.tag,
      draft: node.tag,
      fieldError: "",
    });
  }

  function handleCloseRename() {
    if (renameTagMutation.isPending) {
      return;
    }

    setRenameState(null);
  }

  async function handleRenameSubmit(newTag: string) {
    if (!renameState || saveDisabled) {
      return;
    }

    try {
      await renameTagMutation.mutateAsync({
        oldTag: renameState.oldTag,
        newTag,
      });
      setRenameState(null);
      toast.success("标签名称已更新");
    } catch (error) {
      setRenameState((current) =>
        current
          ? {
              ...current,
              fieldError: toUserMessage(error, "重命名失败"),
            }
          : current,
      );
    }
  }

  return (
    <>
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
              <TagTreeNodeItem
                key={node.tag}
                node={node}
                onSelectTag={onSelectTag}
                onStartRename={handleStartRename}
              />
            ))}
          </div>
        ) : null}
      </section>

      <TagPickerDialog
        open={Boolean(renameState)}
        variant="rename"
        targetTag={renameState?.oldTag}
        draft={renameState?.draft ?? ""}
        excludeTags={renameState?.oldTag ? [renameState.oldTag] : []}
        error={dialogError}
        submitDisabled={saveDisabled}
        submitting={renameTagMutation.isPending}
        onOpenChange={(open) => {
          if (!open) {
            handleCloseRename();
          }
        }}
        onDraftChange={(value) =>
          setRenameState((current) =>
            current
              ? {
                  ...current,
                  draft: value,
                  fieldError: "",
                }
              : current,
          )
        }
        onSubmit={handleRenameSubmit}
      />
    </>
  );
}
