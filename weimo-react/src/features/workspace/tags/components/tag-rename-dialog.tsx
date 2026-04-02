"use client";

import type { FormEvent } from "react";
import { useId } from "react";
import { Check } from "lucide-react";

import { cn } from "@/infra/utils/cn";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { InputShell, inputShellFieldClassName } from "@/shared/ui/input-shell";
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
        <div className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-3">
          <InputShell
            radius="soft"
            className="rounded-[1.15rem]"
            leading={
              <span className="select-none text-base text-muted-foreground" aria-hidden>
                #
              </span>
            }
          >
            <Input
              id={inputId}
              autoFocus
              value={draft}
              onChange={(event) => onDraftChange(event.target.value)}
              aria-invalid={Boolean(error)}
              aria-describedby={error ? errorId : undefined}
              placeholder="输入标签名称"
              className={cn(inputShellFieldClassName, "px-1 text-base")}
            />
          </InputShell>

          <Button
            type="submit"
            size="icon"
            variant="ghost"
            aria-label={saving ? "保存中" : "保存"}
            aria-busy={saving}
            className="h-8 w-8"
            disabled={saveDisabled}
            onMouseDown={(event) => event.preventDefault()}
          >
            <Check className="h-4 w-4" />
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
