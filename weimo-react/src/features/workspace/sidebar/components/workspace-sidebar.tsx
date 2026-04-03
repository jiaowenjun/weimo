"use client";

import { useRouter } from "next/navigation";

import { ScrollArea } from "@/shared/ui/scroll-area";
import { useResolvedTheme } from "@/features/preferences/hooks/use-resolved-theme";
import { useSessionStore } from "@/features/auth/store/session.store";
import { WorkspaceSidebarHeader } from "@/features/workspace/sidebar/components/workspace-sidebar-header";
import { WorkspaceSidebarShortcuts } from "@/features/workspace/sidebar/components/workspace-sidebar-shortcuts";
import { StatsPanel } from "@/features/workspace/stats/components/stats-panel";
import { TagTree } from "@/features/workspace/tags/components/tag-tree";
import { WORKSPACE_SIDEBAR_CONTENT_PADDING_CLASS } from "@/features/workspace/layout/workspace-layout-classes";
import { useThemeStore } from "@/features/preferences/store/theme.store";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { formatLocalDateInputValue } from "@/features/workspace/filters/lib/date-filter";

interface WorkspaceSidebarProps {
  userName?: string;
  userLoading: boolean;
  activeDate: string;
  hasDateFilter: boolean;
  onSelectDate: (date: string) => void;
  onNavigate?: () => void;
  onCollapse?: () => void;
  onClose?: () => void;
}

export function WorkspaceSidebar({
  userName,
  userLoading,
  activeDate,
  hasDateFilter,
  onSelectDate,
  onNavigate,
  onCollapse,
  onClose,
}: WorkspaceSidebarProps) {
  const router = useRouter();
  const clearSession = useSessionStore((state) => state.clearSession);
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const resetFilters = useWorkspaceFilterStore((state) => state.resetFilters);
  const setTheme = useThemeStore((state) => state.setTheme);
  const resolvedTheme = useResolvedTheme();
  const todayValue = formatLocalDateInputValue();

  const todaySelected = activeDate === todayValue;

  function handleLogout() {
    clearSession();
    router.replace("/");
  }

  function toggleTheme() {
    setTheme(resolvedTheme === "dark" ? "light" : "dark");
  }

  return (
    <div className="flex h-full min-w-0 flex-col overflow-hidden bg-panel-soft/56">
      <WorkspaceSidebarHeader
        userName={userName}
        userLoading={userLoading}
        resolvedTheme={resolvedTheme}
        onToggleTheme={toggleTheme}
        onLogout={handleLogout}
        onCollapse={onCollapse}
        onClose={onClose}
      />

      <ScrollArea className="min-h-0 flex-1">
        <div className={WORKSPACE_SIDEBAR_CONTENT_PADDING_CLASS}>
          <StatsPanel activeDate={activeDate} onSelectDate={onSelectDate} />

          <WorkspaceSidebarShortcuts
            selectedTag={selectedTag}
            hasDateFilter={hasDateFilter}
            todaySelected={todaySelected}
            onShowAll={() => {
              resetFilters();
              onNavigate?.();
            }}
            onShowToday={() => onSelectDate(todayValue)}
          />

          <div className="border-t border-border/60 pt-5">
            <TagTree onSelectTag={onNavigate} />
          </div>
        </div>
      </ScrollArea>
    </div>
  );
}
