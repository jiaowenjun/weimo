import type { ReactNode } from "react";

import { cn } from "@/infra/utils/cn";

interface ErrorStateProps {
  title: string;
  description: string;
  actions?: ReactNode;
  className?: string;
}

export function ErrorState({
  title,
  description,
  actions,
  className,
}: ErrorStateProps) {
  return (
    <div
      className={cn(
        "flex min-h-[240px] flex-col items-center justify-center rounded-[1.5rem] border border-destructive/20 bg-destructive/10 px-6 text-center",
        className,
      )}
    >
      <h3 className="text-lg font-semibold text-destructive">{title}</h3>
      <p className="mt-2 max-w-sm text-sm leading-7 text-destructive/80">
        {description}
      </p>
      {actions ? <div className="mt-5 flex flex-wrap justify-center gap-3">{actions}</div> : null}
    </div>
  );
}
