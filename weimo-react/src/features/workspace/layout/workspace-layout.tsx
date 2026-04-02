import type { ReactNode } from "react";

import { cn } from "@/infra/utils/cn";

interface WorkspaceLayoutProps {
  showDesktopSidebar: boolean;
  sidebar: ReactNode;
  header: ReactNode;
  content: ReactNode;
}

export function WorkspaceLayout({
  showDesktopSidebar,
  sidebar,
  header,
  content,
}: WorkspaceLayoutProps) {
  return (
    <main className="page-shell-frame-tight box-border min-h-dvh">
      <div className="page-shell flex min-h-dvh rounded-[2rem] border border-border/70 bg-panel/90 shadow-soft backdrop-blur lg:items-start">
        <aside
          className={cn(
            "hidden overflow-hidden transition-sidebar lg:sticky lg:top-0 lg:block lg:h-dvh lg:shrink-0 lg:self-start",
            showDesktopSidebar ? "lg:w-[var(--workspace-sidebar-width)]" : "lg:w-0",
          )}
        >
          <div className="h-full w-[var(--workspace-sidebar-width)] overflow-hidden rounded-l-[1.95rem] border-r border-border/70">
            {sidebar}
          </div>
        </aside>

        <section
          className={cn(
            "flex min-h-dvh min-w-0 flex-1 flex-col overflow-hidden rounded-[1.95rem] transition-sidebar",
            showDesktopSidebar && "lg:rounded-l-none",
          )}
        >
          {header}
          {content}
        </section>
      </div>
    </main>
  );
}
