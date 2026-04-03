"use client";

import type { CSSProperties } from "react";

import { Skeleton } from "@/shared/ui/skeleton";
import { useWorkspaceStatsQuery } from "@/features/workspace/stats/query/use-workspace-stats-query";
import {
  buildHeatmapDays,
  buildHeatmapMonthLabels,
  formatHeatmapDateKey,
  getHeatmapLevel,
} from "@/features/workspace/stats/lib/heatmap";
import { cn } from "@/infra/utils/cn";

type HeatmapLayoutStyle = CSSProperties & {
  "--heatmap-cell-size": string;
  "--heatmap-column-gap": string;
};

const heatmapLayoutStyle: HeatmapLayoutStyle = {
  "--heatmap-cell-size": "0.875rem",
  "--heatmap-column-gap": "0.25rem",
};

function getHeatmapMonthLabelOffset(columnIndex: number) {
  return `calc(${columnIndex} * (var(--heatmap-cell-size) + var(--heatmap-column-gap)))`;
}

function StatsMetric({
  value,
  label,
}: {
  value: string | number;
  label: string;
}) {
  return (
    <div className="space-y-1">
      <p className="text-[2rem] font-semibold tracking-[-0.05em] text-foreground">{value}</p>
      <p className="text-xs text-muted-foreground">{label}</p>
    </div>
  );
}

function Heatmap({
  activeDate,
  data,
  onSelectDate,
}: {
  activeDate: string;
  data: Array<[number, number]>;
  onSelectDate: (date: string) => void;
}) {
  const cells = buildHeatmapDays(data);
  const labels = buildHeatmapMonthLabels(cells);
  const today = formatHeatmapDateKey(new Date());

  return (
    <div
      className="flex justify-center rounded-[1.35rem] bg-transparent px-3 py-3"
      style={heatmapLayoutStyle}
    >
      <div className="inline-flex min-w-0 max-w-full flex-col items-stretch">
        <div className="grid grid-flow-col auto-cols-[var(--heatmap-cell-size)] grid-rows-7 justify-start gap-[var(--heatmap-column-gap)]">
          {cells.map((cell) => (
            <button
              key={cell.date}
              type="button"
              title={`${cell.date}：${cell.count} 条，点击查看当天笔记`}
              aria-label={`${cell.date}，${cell.count} 条笔记，点击按日筛选`}
              aria-pressed={activeDate === cell.date}
              className={cn(
                "heat-cell",
                `heat-level-${getHeatmapLevel(cell.count)}`,
                activeDate === cell.date ? "heat-cell-active" : "",
                cell.date === today ? "heat-cell-today" : "",
              )}
              onClick={() => onSelectDate(cell.date)}
            />
          ))}
        </div>

        <div className="relative mt-3 h-4 overflow-visible text-[11px] text-muted-foreground">
          {labels.map((label) => (
            <span
              key={`${label.name}-${label.columnIndex}`}
              className="absolute top-0 whitespace-nowrap"
              style={{ left: getHeatmapMonthLabelOffset(label.columnIndex) }}
            >
              {label.name}
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}

export function StatsPanel({
  activeDate,
  onSelectDate,
}: {
  activeDate: string;
  onSelectDate: (date: string) => void;
}) {
  const { data: stats, isLoading } = useWorkspaceStatsQuery();

  if (isLoading) {
    return (
      <section className="space-y-4">
        <div className="grid grid-cols-3 gap-3">
          <Skeleton className="h-14 rounded-xl" />
          <Skeleton className="h-14 rounded-xl" />
          <Skeleton className="h-14 rounded-xl" />
        </div>
        <Skeleton className="h-28 rounded-[1.35rem]" />
      </section>
    );
  }

  if (!stats) {
    return (
      <section className="rounded-[1.35rem] bg-background/70 px-4 py-4 text-sm text-muted-foreground">
        暂时还拿不到统计信息。
      </section>
    );
  }

  return (
    <section className="space-y-4">
      <div className="grid grid-cols-3 gap-3 border-b border-border/60 pb-4">
        <StatsMetric value={stats.note_count} label="笔记" />
        <StatsMetric value={stats.tag_count} label="标签" />
        <StatsMetric value={stats.daily_note_count.length} label="天" />
      </div>

      <Heatmap activeDate={activeDate} data={stats.daily_note_count} onSelectDate={onSelectDate} />
    </section>
  );
}
