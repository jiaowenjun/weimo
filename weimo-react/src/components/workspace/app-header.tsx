"use client";

import { Menu, Moon, Sun } from "lucide-react";
import { useRouter } from "next/navigation";

import { Button } from "@/components/ui/button";
import { useResolvedTheme } from "@/hooks/use-resolved-theme";
import { useAuthStore } from "@/store/auth-store";
import { useUiStore } from "@/store/ui-store";

interface AppHeaderProps {
  userName?: string;
  userLoading: boolean;
  onOpenSidebar: () => void;
}

export function AppHeader({
  userName,
  userLoading,
  onOpenSidebar,
}: AppHeaderProps) {
  const router = useRouter();
  const clearAuth = useAuthStore((state) => state.clearAuth);
  const setTheme = useUiStore((state) => state.setTheme);
  const resolvedTheme = useResolvedTheme();

  function toggleTheme() {
    setTheme(resolvedTheme === "dark" ? "light" : "dark");
  }

  function handleLogout() {
    clearAuth();
    router.replace("/");
  }

  return (
    <header className="flex items-center justify-between gap-3 rounded-[2rem] border border-border/70 bg-panel/92 px-4 py-3 shadow-soft backdrop-blur sm:px-5">
      <div className="flex min-w-0 items-center gap-2">
        <Button variant="ghost" size="icon" className="lg:hidden" onClick={onOpenSidebar}>
          <Menu />
        </Button>
        <div className="min-w-0">
          <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">Weimo</p>
          <p className="truncate text-lg font-semibold tracking-[-0.02em]">笔记工作台</p>
        </div>
      </div>

      <div className="flex items-center gap-2 sm:gap-3">
        <Button variant="ghost" size="icon" onClick={toggleTheme} aria-label="切换主题">
          {resolvedTheme === "dark" ? <Sun /> : <Moon />}
        </Button>
        <div className="hidden min-w-0 text-right sm:block">
          <p className="truncate text-sm font-medium">
            {userLoading ? "正在加载…" : userName || "匿名用户"}
          </p>
          <p className="text-xs text-muted-foreground">已连接到 weimo-server</p>
        </div>
        <Button variant="outline" onClick={handleLogout}>
          登出
        </Button>
      </div>
    </header>
  );
}
