"use client";

import { workspaceSidebarNavItemVariants } from "@/features/workspace/workspace-ui-styles";

interface WorkspaceSidebarShortcutsProps {
  selectedTag: string;
  hasDateFilter: boolean;
  todaySelected: boolean;
  onShowAll: () => void;
  onShowToday: () => void;
}

export function WorkspaceSidebarShortcuts({
  selectedTag,
  hasDateFilter,
  todaySelected,
  onShowAll,
  onShowToday,
}: WorkspaceSidebarShortcutsProps) {
  const allNotesSelected = selectedTag === "" && !hasDateFilter;

  return (
    <section className="space-y-2 border-t border-border/60 pt-5">
      <div className="space-y-1">
        <button
          type="button"
          onClick={onShowAll}
          className={workspaceSidebarNavItemVariants({
            intent: allNotesSelected ? "primary" : "secondary",
            selected: allNotesSelected,
          })}
        >
          全部笔记
        </button>
        <button
          type="button"
          onClick={onShowToday}
          className={workspaceSidebarNavItemVariants({
            intent: todaySelected ? "primary" : "secondary",
            selected: todaySelected,
          })}
        >
          今日回看
        </button>
      </div>
    </section>
  );
}
