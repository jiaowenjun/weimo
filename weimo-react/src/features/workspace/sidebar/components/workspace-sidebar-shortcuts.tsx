"use client";

import { workspaceSidebarNavItemVariants } from "@/features/workspace/workspace-ui-styles";

interface WorkspaceSidebarShortcutsProps {
  selectedTag: string;
  todaySelected: boolean;
  onShowAll: () => void;
  onShowToday: () => void;
}

export function WorkspaceSidebarShortcuts({
  selectedTag,
  todaySelected,
  onShowAll,
  onShowToday,
}: WorkspaceSidebarShortcutsProps) {
  return (
    <section className="space-y-2 border-t border-border/60 pt-5">
      <div className="space-y-1">
        <button
          type="button"
          onClick={onShowAll}
          className={workspaceSidebarNavItemVariants({
            intent: "primary",
            selected: selectedTag === "",
          })}
        >
          全部笔记
        </button>
        <button
          type="button"
          onClick={onShowToday}
          className={workspaceSidebarNavItemVariants({
            intent: "secondary",
            selected: todaySelected,
          })}
        >
          今日回看
        </button>
      </div>
    </section>
  );
}
