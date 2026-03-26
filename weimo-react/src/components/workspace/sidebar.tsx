"use client";

import { useMemo } from "react";
import { LogOut, Moon, Sun, X } from "lucide-react";
import { useRouter } from "next/navigation";

import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { StatsPanel } from "@/components/workspace/stats-panel";
import { TagTree } from "@/components/workspace/tag-tree";
import { useResolvedTheme } from "@/hooks/use-resolved-theme";
import { cn } from "@/lib/utils";
import { useAuthStore } from "@/store/auth-store";
import { useUiStore } from "@/store/ui-store";

export function Sidebar({
  userName,
  userLoading,
  activeDate,
  onSelectDate,
  onNavigate,
  onClose,
}: {
  userName?: string;
  userLoading: boolean;
  activeDate: string;
  onSelectDate: (date: string) => void;
  onNavigate?: () => void;
  onClose?: () => void;
}) {
  const router = useRouter();
  const clearAuth = useAuthStore((state) => state.clearAuth);
  const selectedTag = useUiStore((state) => state.selectedTag);
  const setSelectedTag = useUiStore((state) => state.setSelectedTag);
  const setTheme = useUiStore((state) => state.setTheme);
  const resolvedTheme = useResolvedTheme();
  const todayValue = useMemo(() => {
    const today = new Date();
    const year = today.getFullYear();
    const month = String(today.getMonth() + 1).padStart(2, "0");
    const day = String(today.getDate()).padStart(2, "0");
    return `${year}-${month}-${day}`;
  }, []);

  const todaySelected = activeDate === todayValue;

  function toggleTheme() {
    setTheme(resolvedTheme === "dark" ? "light" : "dark");
  }

  function handleLogout() {
    clearAuth();
    router.replace("/");
  }

  return (
    <div className="flex h-full min-w-0 flex-col overflow-hidden bg-panel-soft/56">
      <div className="border-b border-border/70 px-4 py-4 sm:px-5 lg:py-0">
        <div className="flex min-h-10 items-center justify-between gap-3 lg:min-h-[72px]">
          <p className="text-base leading-none font-semibold tracking-[-0.03em] text-foreground">
            {userLoading ? "正在加载…" : userName || "匿名用户"}
          </p>

          <div className="flex items-center gap-1">
            <Button variant="ghost" size="icon" onClick={toggleTheme} aria-label="切换主题">
              {resolvedTheme === "dark" ? <Sun /> : <Moon />}
            </Button>
            <Button variant="ghost" size="icon" onClick={handleLogout} aria-label="登出">
              <LogOut />
            </Button>
            {onClose ? (
              <Button variant="ghost" size="icon" onClick={onClose} aria-label="关闭侧边栏">
                <X />
              </Button>
            ) : null}
          </div>
        </div>
      </div>

      <ScrollArea className="min-h-0 flex-1">
        <div className="min-w-0 space-y-6 px-4 py-5 pr-3 sm:px-5 sm:pr-4">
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
                  "flex min-w-0 w-full items-center rounded-[1rem] px-3 py-2.5 text-sm transition-colors",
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
                  "flex min-w-0 w-full items-center rounded-[1rem] px-3 py-2.5 text-sm transition-colors",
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
