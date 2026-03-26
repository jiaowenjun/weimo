"use client";

import { ChartColumn, Flame, PenSquare } from "lucide-react";

import { Skeleton } from "@/components/ui/skeleton";
import { useStatsQuery } from "@/hooks/use-weimo-data";
import { cn } from "@/lib/utils";
import { buildHeatmapDays, buildHeatmapMonthLabels, getHeatmapLevel } from "@/lib/heatmap";
import { getWordCountDisplay } from "@/lib/memo";

function StatsMetric({
  icon,
  value,
  label,
}: {
  icon: React.ReactNode;
  value: string | number;
  label: string;
}) {
  return (
    <div className="space-y-2 rounded-[1.35rem] border border-border/70 bg-panel px-4 py-4">
      <div className="text-primary">{icon}</div>
      <p className="text-2xl font-semibold tracking-[-0.03em]">{value}</p>
      <p className="text-xs uppercase tracking-[0.24em] text-muted-foreground">{label}</p>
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

  return (
    <div className="rounded-[1.5rem] border border-border/70 bg-panel px-4 py-4">
      <div className="grid grid-flow-col grid-rows-7 gap-1">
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
            )}
            onClick={() => onSelectDate(cell.date)}
          />
        ))}
      </div>

      <div className="relative mt-3 h-4 text-[11px] text-muted-foreground">
        {labels.map((label) => (
          <span
            key={`${label.name}-${label.columnIndex}`}
            className="absolute top-0"
            style={{ left: `${label.columnIndex * 16}px` }}
          >
            {label.name}
          </span>
        ))}
      </div>

      <p className="mt-4 text-xs leading-6 text-muted-foreground">
        点击热力格可按日筛选笔记。
      </p>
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
  const { data: stats, isLoading } = useStatsQuery();

  if (isLoading) {
    return (
      <section className="space-y-4 rounded-[2rem] border border-border/70 bg-panel-soft px-4 py-4">
        <div className="grid grid-cols-3 gap-3">
          <Skeleton className="h-24 rounded-[1.35rem]" />
          <Skeleton className="h-24 rounded-[1.35rem]" />
          <Skeleton className="h-24 rounded-[1.35rem]" />
        </div>
        <Skeleton className="h-28 rounded-[1.5rem]" />
      </section>
    );
  }

  if (!stats) {
    return (
      <section className="rounded-[2rem] border border-border/70 bg-panel-soft px-4 py-4 text-sm text-muted-foreground">
        暂时还拿不到统计信息。
      </section>
    );
  }

  const wordCount = getWordCountDisplay(stats.word_count);

  return (
    <section className="space-y-4 rounded-[2rem] border border-border/70 bg-panel-soft px-4 py-4 shadow-soft">
      <div>
        <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
          Workspace Stats
        </p>
        <h2 className="mt-1 text-lg font-semibold tracking-[-0.02em]">记录节奏</h2>
      </div>

      <div className="grid grid-cols-3 gap-3">
        <StatsMetric icon={<PenSquare className="h-4 w-4" />} value={stats.note_count} label="笔记" />
        <StatsMetric icon={<Flame className="h-4 w-4" />} value={stats.daily_note_count.length} label="天数" />
        <StatsMetric
          icon={<ChartColumn className="h-4 w-4" />}
          value={wordCount.value}
          label={wordCount.unit}
        />
      </div>

      <Heatmap activeDate={activeDate} data={stats.daily_note_count} onSelectDate={onSelectDate} />
    </section>
  );
}
