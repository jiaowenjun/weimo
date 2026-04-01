import type { ReactNode } from "react";

import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "@/infra/utils/cn";

export const inputShellVariants = cva(
  "transition-interactive-colors flex min-w-0 items-center border border-border/70 focus-within:ring-2 focus-within:ring-ring",
  {
    variants: {
      size: {
        sm: "h-9 px-3",
        md: "h-11 px-3",
      },
      radius: {
        soft: "rounded-xl",
        pill: "rounded-full",
      },
      surface: {
        panel: "bg-panel-soft/82 shadow-[inset_0_1px_0_rgba(255,255,255,0.18)]",
        background: "bg-background/78",
      },
    },
    defaultVariants: {
      size: "md",
      radius: "pill",
      surface: "panel",
    },
  },
);

export const inputShellFieldClassName =
  "h-full min-w-0 flex-1 border-none bg-transparent shadow-none focus-visible:ring-0";

interface InputShellProps extends VariantProps<typeof inputShellVariants> {
  children: ReactNode;
  leading?: ReactNode;
  trailing?: ReactNode;
  className?: string;
}

export function InputShell({
  children,
  leading,
  trailing,
  size,
  radius,
  surface,
  className,
}: InputShellProps) {
  return (
    <div className={cn(inputShellVariants({ size, radius, surface }), className)}>
      {leading}
      {children}
      {trailing}
    </div>
  );
}
