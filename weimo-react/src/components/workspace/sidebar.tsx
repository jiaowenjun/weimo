"use client";

import { ScrollArea } from "@/components/ui/scroll-area";
import { StatsPanel } from "@/components/workspace/stats-panel";
import { TagTree } from "@/components/workspace/tag-tree";

export function Sidebar() {
  return (
    <ScrollArea className="h-full">
      <div className="space-y-4 pr-2">
        <StatsPanel />
        <TagTree />
      </div>
    </ScrollArea>
  );
}
