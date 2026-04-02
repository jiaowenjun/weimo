"use client";

import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/shared/ui/sheet";
import { WorkspaceSidebar } from "@/features/workspace/sidebar/components/workspace-sidebar";
import { createSidebarSheetPreset } from "@/shared/motion/presets";

const workspaceSidebarSheetMotion = createSidebarSheetPreset("left");

interface WorkspaceSidebarSheetProps {
  open: boolean;
  userName?: string;
  userLoading: boolean;
  activeDate: string;
  hasDateFilter: boolean;
  onOpenChange: (open: boolean) => void;
  onSelectDate: (date: string) => void;
}

export function WorkspaceSidebarSheet({
  open,
  userName,
  userLoading,
  activeDate,
  hasDateFilter,
  onOpenChange,
  onSelectDate,
}: WorkspaceSidebarSheetProps) {
  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent
        side="left"
        hideCloseButton
        motionPreset={workspaceSidebarSheetMotion}
        className="box-border flex w-screen max-w-[var(--workspace-sidebar-width)] flex-col overflow-hidden p-0 lg:hidden"
      >
        <SheetHeader className="sr-only">
          <SheetTitle>侧栏</SheetTitle>
          <SheetDescription>统计与标签筛选会在这里保持同步。</SheetDescription>
        </SheetHeader>
        <WorkspaceSidebar
          userName={userName}
          userLoading={userLoading}
          activeDate={activeDate}
          hasDateFilter={hasDateFilter}
          onSelectDate={onSelectDate}
          onNavigate={() => onOpenChange(false)}
          onClose={() => onOpenChange(false)}
        />
      </SheetContent>
    </Sheet>
  );
}
