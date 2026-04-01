"use client";

import type { FormEvent } from "react";
import { useId } from "react";
import { Hash, LoaderCircle } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";

interface TagRenameDialogProps {
  open: boolean;
  draft: string;
  error: string;
  saving: boolean;
  saveDisabled: boolean;
  onOpenChange: (open: boolean) => void;
  onDraftChange: (value: string) => void;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
}

export function TagRenameDialog({
  open,
  draft,
  error,
  saving,
  saveDisabled,
  onOpenChange,
  onDraftChange,
  onSubmit,
}: TagRenameDialogProps) {
  const inputId = useId();
  const errorId = useId();

  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={onOpenChange}
      title="编辑名称"
      description="使用标签层级格式创建多级标签。"
      desktopContentClassName="w-[min(calc(100vw-1rem),32rem)] rounded-[1.7rem] border-border/70 bg-panel/96 p-4 lg:p-5"
      mobileContentClassName="gap-2"
      titleClassName="text-base tracking-[-0.02em]"
    >
      <form className="space-y-3" onSubmit={onSubmit}>
        <div className="grid grid-cols-[auto_minmax(0,1fr)_auto] items-stretch gap-3">
          <div className="flex h-14 w-14 items-center justify-center rounded-[1.15rem] border border-border/70 bg-panel-soft/88 text-muted-foreground shadow-[inset_0_1px_0_rgba(255,255,255,0.12)]">
            <Hash className="h-6 w-6" />
          </div>

          <Input
            id={inputId}
            autoFocus
            value={draft}
            onChange={(event) => onDraftChange(event.target.value)}
            aria-invalid={Boolean(error)}
            aria-describedby={error ? errorId : undefined}
            placeholder="输入标签名称"
            className="h-14 rounded-[1.15rem] border-border/70 bg-background/82 px-4 text-lg tracking-[-0.03em] shadow-none"
          />

          <Button type="submit" className="h-14 rounded-[1.15rem] px-5" disabled={saveDisabled}>
            {saving ? (
              <>
                <LoaderCircle className="animate-spin" />
                保存中
              </>
            ) : (
              "保存"
            )}
          </Button>
        </div>

        {error ? (
          <p id={errorId} className="text-sm text-destructive">
            {error}
          </p>
        ) : (
          <p className="text-sm text-muted-foreground">
            支持使用 <span className="font-medium text-foreground">/</span> 创建多级标签。
          </p>
        )}
      </form>
    </ResponsiveDialog>
  );
}
