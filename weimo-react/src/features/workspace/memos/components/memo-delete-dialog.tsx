"use client";

import { Button } from "@/shared/ui/button";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";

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
      desktopContentClassName="w-[min(92vw,28rem)]"
    >
      <div className="flex flex-col-reverse gap-2 lg:flex-row lg:justify-end">
        <Button variant="outline" onClick={() => onOpenChange(false)}>
          取消
        </Button>
        <Button variant="destructive" onClick={onConfirm} disabled={deleting}>
          删除
        </Button>
      </div>
    </ResponsiveDialog>
  );
}
