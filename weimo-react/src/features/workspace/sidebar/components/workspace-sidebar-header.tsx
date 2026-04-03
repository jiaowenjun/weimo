"use client";

import { LogOut, Moon, PanelLeftClose, Sun, X } from "lucide-react";

import { Button } from "@/shared/ui/button";
import { smallIconButtonVariants } from "@/shared/ui/interactive-styles";
import {
  WORKSPACE_HEADER_DESKTOP_MIN_HEIGHT_CLASS,
  WORKSPACE_HEADER_MOBILE_PADDING_CLASS,
} from "@/features/workspace/layout/workspace-header";
import { WORKSPACE_SIDEBAR_HEADER_SURFACE_CLASS_NAME } from "@/features/workspace/layout/workspace-layout-classes";
import { cn } from "@/infra/utils/cn";

interface WorkspaceSidebarHeaderProps {
  userName?: string;
  userLoading: boolean;
  resolvedTheme: "light" | "dark";
  onToggleTheme: () => void;
  onLogout: () => void;
  onCollapse?: () => void;
  onClose?: () => void;
}

export function WorkspaceSidebarHeader({
  userName,
  userLoading,
  resolvedTheme,
  onToggleTheme,
  onLogout,
  onCollapse,
  onClose,
}: WorkspaceSidebarHeaderProps) {
  return (
    <div
      className={cn(
        WORKSPACE_SIDEBAR_HEADER_SURFACE_CLASS_NAME,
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
              className={smallIconButtonVariants()}
              onClick={onToggleTheme}
              aria-label="切换主题"
            >
              {resolvedTheme === "dark" ? <Sun /> : <Moon />}
            </Button>
            <Button
              variant="ghost"
              size="icon"
              className={smallIconButtonVariants()}
              onClick={onLogout}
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
            className={smallIconButtonVariants()}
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
            className={smallIconButtonVariants()}
            onClick={onClose}
            aria-label="关闭侧边栏"
          >
            <X />
          </Button>
        ) : null}
      </div>
    </div>
  );
}
