import type { ReactNode } from "react";

import { cn } from "@/infra/utils/cn";

interface PageShellProps {
  children: ReactNode;
  className?: string;
}

export function PageShell({ children, className }: PageShellProps) {
  return (
    <main className={cn("page-shell-frame min-h-screen", className)}>
      <div className="page-shell flex min-h-screen overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur">
        {children}
      </div>
    </main>
  );
}
