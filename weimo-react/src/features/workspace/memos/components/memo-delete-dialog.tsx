"use client";

import { Button } from "@/shared/ui/button";
import { DialogFooter } from "@/shared/ui/dialog";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import { desktopSimpleDialogWidthPresets } from "@/shared/ui/responsive-surface-presets";

interface MemoDeleteDialogProps {
  open: boolean;
  deleting: boolean;
  onOpenChange: (open: boolean) => void;
  onConfirm: () => void;
}

export function MemoDeleteDialog({
  open,
  deleting,
  onOpenChange,
  onConfirm,
}: MemoDeleteDialogProps) {
  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={onOpenChange}
      title="删除笔记"
      description="确定删除这条笔记？这个操作无法撤销。"
      desktopContentClassName={desktopSimpleDialogWidthPresets.md}
    >
      <DialogFooter>
        <Button variant="outline" onClick={() => onOpenChange(false)}>
          取消
        </Button>
        <Button variant="destructive" onClick={onConfirm} disabled={deleting}>
          删除
        </Button>
      </DialogFooter>
    </ResponsiveDialog>
  );
}
