"use client";

import { FormEvent, useMemo, useState } from "react";
import { toast } from "sonner";

import { Skeleton } from "@/shared/ui/skeleton";
import type { TagTree as TagTreeNode } from "@/features/workspace/model/workspace.types";
import { TagRenameDialog } from "@/features/workspace/tags/components/tag-rename-dialog";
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
  const [renameDialog, setRenameDialog] = useState<RenameDialogState | null>(null);

  const trimmedRenameDraft = renameDialog?.draft.trim() ?? "";
  const renameUnchanged = useMemo(
    () => trimmedRenameDraft === renameDialog?.oldTag,
    [renameDialog?.oldTag, trimmedRenameDraft],
  );
  const validationError =
    renameDialog && trimmedRenameDraft.length === 0 ? "请输入标签名称" : "";
  const dialogError = renameDialog?.fieldError || validationError;
  const saveDisabled =
    !renameDialog ||
    trimmedRenameDraft.length === 0 ||
    renameUnchanged ||
    renameTagMutation.isPending;

  function handleStartRename(node: TagTreeNode) {
    setRenameDialog({
      oldTag: node.tag,
      draft: node.tag,
      fieldError: "",
    });
  }

  function handleCloseRenameDialog() {
    if (renameTagMutation.isPending) {
      return;
    }

    setRenameDialog(null);
  }

  async function handleRenameSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    if (!renameDialog || saveDisabled) {
      return;
    }

    try {
      await renameTagMutation.mutateAsync({
        oldTag: renameDialog.oldTag,
        newTag: trimmedRenameDraft,
      });
      setRenameDialog(null);
      toast.success("标签名称已更新");
    } catch (error) {
      setRenameDialog((current) =>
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

      <TagRenameDialog
        open={Boolean(renameDialog)}
        draft={renameDialog?.draft ?? ""}
        error={dialogError}
        saving={renameTagMutation.isPending}
        saveDisabled={saveDisabled}
        onOpenChange={(open) => !open && handleCloseRenameDialog()}
        onDraftChange={(value) =>
          setRenameDialog((current) =>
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
