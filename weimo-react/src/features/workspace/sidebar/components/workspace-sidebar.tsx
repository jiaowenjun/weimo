"use client";

import { LogOut, Moon, PanelLeftClose, Sun, X } from "lucide-react";
import { useRouter } from "next/navigation";

import { Button } from "@/shared/ui/button";
import { ScrollArea } from "@/shared/ui/scroll-area";
import { useResolvedTheme } from "@/features/preferences/hooks/use-resolved-theme";
import { useSessionStore } from "@/features/auth/store/session.store";
import {
  WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
  WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
} from "@/features/workspace/layout/workspace-header";
import { StatsPanel } from "@/features/workspace/stats/components/stats-panel";
import { TagTree } from "@/features/workspace/tags/components/tag-tree";
import { useThemeStore } from "@/features/preferences/store/theme.store";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { formatLocalDateInputValue } from "@/features/workspace/filters/lib/date-filter";
import { cn } from "@/infra/utils/cn";

interface WorkspaceSidebarProps {
  userName?: string;
  userLoading: boolean;
  activeDate: string;
  onSelectDate: (date: string) => void;
  onNavigate?: () => void;
  onCollapse?: () => void;
  onClose?: () => void;
}

export function WorkspaceSidebar({
  userName,
  userLoading,
  activeDate,
  onSelectDate,
  onNavigate,
  onCollapse,
  onClose,
}: WorkspaceSidebarProps) {
  const router = useRouter();
  const clearSession = useSessionStore((state) => state.clearSession);
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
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
      <div
        className={cn(
          "border-b border-border/70 lg:px-5 lg:py-0",
          WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
        )}
      >
        <div
          className={cn(
            "flex min-h-10 items-center justify-between gap-3",
            WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
          )}
        >
          <div className="flex min-w-0 items-center gap-3">
            <p className="truncate text-base leading-none font-semibold tracking-[-0.03em] text-foreground">
              {userLoading ? "正在加载…" : userName || "匿名用户"}
            </p>
            <div className="flex shrink-0 items-center gap-1">
              <Button
                variant="ghost"
                size="icon"
                className="h-8 w-8 shrink-0"
                onClick={toggleTheme}
                aria-label="切换主题"
              >
                {resolvedTheme === "dark" ? <Sun /> : <Moon />}
              </Button>
              <Button
                variant="ghost"
                size="icon"
                className="h-8 w-8 shrink-0"
                onClick={handleLogout}
                aria-label="登出"
              >
                <LogOut />
              </Button>
            </div>
          </div>

          {onCollapse ? (
            <Button
              variant="ghost"
              size="icon"
              className="h-8 w-8 shrink-0"
              onClick={onCollapse}
              aria-label="收起侧边栏"
            >
              <PanelLeftClose />
            </Button>
          ) : null}

          {!onCollapse && onClose ? (
            <Button
              variant="ghost"
              size="icon"
              className="h-8 w-8 shrink-0"
              onClick={onClose}
              aria-label="关闭侧边栏"
            >
              <X />
            </Button>
          ) : null}
        </div>
      </div>

      <ScrollArea className="min-h-0 flex-1">
        <div className="min-w-0 space-y-3 px-4 py-5 pr-3 lg:px-5 lg:pr-4">
          <StatsPanel activeDate={activeDate} onSelectDate={onSelectDate} />

          <section className="space-y-2 border-t border-border/60 pt-5">
            <div className="space-y-1">
              <button
                type="button"
                onClick={() => {
                  setSelectedTag("");
                  onNavigate?.();
                }}
                className={cn(
                  "transition-interactive-colors flex min-w-0 w-full items-center rounded-[1rem] px-3 py-2.5 text-sm",
                  selectedTag === ""
                    ? "bg-primary text-primary-foreground"
                    : "text-foreground hover:bg-background/70",
                )}
              >
                全部笔记
              </button>
              <button
                type="button"
                onClick={() => onSelectDate(todayValue)}
                className={cn(
                  "transition-interactive-colors flex min-w-0 w-full items-center rounded-[1rem] px-3 py-2.5 text-sm",
                  todaySelected
                    ? "bg-background text-foreground"
                    : "text-muted-foreground hover:bg-background/70 hover:text-foreground",
                )}
              >
                今日回看
              </button>
            </div>
          </section>

          <div className="border-t border-border/60 pt-5">
            <TagTree onSelectTag={onNavigate} />
          </div>
        </div>
      </ScrollArea>
    </div>
  );
}
