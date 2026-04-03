"use client";

import type { ReactNode } from "react";
import { Check, X } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { cn } from "@/infra/utils/cn";

export interface ModalTopBarAction {
  ariaLabel: string;
  disabled?: boolean;
  form?: string;
  onAction?: () => void;
  type?: "button" | "submit";
}

/** 移动端底栏 / 触摸设备任务弹层：带描边，便于识别可点区域 */
export const modalTopBarIconButtonClassName =
  "h-9 w-9 shrink-0 rounded-full border border-border/70 bg-background/72 text-muted-foreground shadow-none hover:bg-accent/80 hover:text-foreground [&_svg]:size-5";

/** 电脑端居中对话框：无边框，与面板内 ghost 图标按钮一致 */
export const modalTopBarIconButtonClassNameDesktop =
  "h-9 w-9 shrink-0 rounded-full border-0 bg-transparent text-muted-foreground shadow-none hover:bg-accent/80 hover:text-foreground [&_svg]:size-5";

interface ModalTopBarProps {
  title?: ReactNode;
  onClose?: () => void;
  action?: ModalTopBarAction;
  className?: string;
  iconButtonClassName?: string;
}

export function ModalTopBar({
  title,
  onClose,
  action,
  className,
  iconButtonClassName = modalTopBarIconButtonClassName,
}: ModalTopBarProps) {
  return (
    <div
      className={cn(
        "grid grid-cols-[2.25rem_minmax(0,1fr)_2.25rem] items-center gap-3",
        className,
      )}
    >
      {onClose ? (
        <Button
          type="button"
          size="icon"
          variant="ghost"
          className={iconButtonClassName}
          aria-label="关闭"
          onClick={onClose}
        >
          <X className="size-5" />
        </Button>
      ) : (
        <span aria-hidden className="block h-9 w-9 shrink-0" />
      )}

      <div className="min-w-0 text-center">{title}</div>

      {action ? (
        <Button
          type={action.type ?? "button"}
          size="icon"
          variant="ghost"
          form={action.form}
          className={iconButtonClassName}
          aria-label={action.ariaLabel}
          disabled={action.disabled}
          onClick={action.onAction}
        >
          <Check className="size-5" />
        </Button>
      ) : (
        <span aria-hidden className="block h-9 w-9 shrink-0" />
      )}
    </div>
  );
}
