import type { ReactNode } from "react";

import { cn } from "@/infra/utils/cn";

interface PageShellProps {
  children: ReactNode;
  className?: string;
  /** Merged into the inner `.page-shell` wrapper (e.g. overflow for scrollable auth pages). */
  innerClassName?: string;
}

export function PageShell({
  children,
  className,
  innerClassName,
}: PageShellProps) {
  return (
    <main className={cn("page-shell-frame min-h-screen", className)}>
      <div
        className={cn(
          "page-shell flex min-h-screen overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur",
          innerClassName,
        )}
      >
        {children}
      </div>
    </main>
  );
}
