import type { DailyNoteCount } from "@/features/workspace/model/workspace.types";

export interface HeatmapCell {
  date: string;
  count: number;
}

export interface HeatmapMonthLabel {
  name: string;
  columnIndex: number;
}

function parseHeatmapDateParts(date: string) {
  const [, month, day] = date.split("-").map(Number);
  return { month, day };
}

function startOfIsoWeek(date: Date) {
  const current = new Date(date);
  const day = current.getDay();
  const diff = day === 0 ? -6 : 1 - day;
  current.setDate(current.getDate() + diff);
  current.setHours(0, 0, 0, 0);
  return current;
}

function endOfIsoWeek(date: Date) {
  const current = startOfIsoWeek(date);
  current.setDate(current.getDate() + 6);
  current.setHours(23, 59, 59, 999);
  return current;
}

export function formatHeatmapDateKey(input: Date) {
  const year = input.getFullYear();
  const month = String(input.getMonth() + 1).padStart(2, "0");
  const day = String(input.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

function formatDateInt(input: Date) {
  return Number(formatHeatmapDateKey(input).replaceAll("-", ""));
}

export function buildHeatmapDays(data: DailyNoteCount, totalDays = 84) {
  const endDate = new Date();
  const startDate = new Date();
  startDate.setDate(endDate.getDate() - totalDays);

  const start = startOfIsoWeek(startDate);
  const end = endOfIsoWeek(endDate);
  const map = new Map<number, number>(data);
  const result: HeatmapCell[] = [];

  const cursor = new Date(start);
  while (cursor <= end) {
    result.push({
      date: formatHeatmapDateKey(cursor),
      count: map.get(formatDateInt(cursor)) ?? 0,
    });
    cursor.setDate(cursor.getDate() + 1);
  }

  return result;
}

export function buildHeatmapMonthLabels(cells: HeatmapCell[]) {
  const labels: HeatmapMonthLabel[] = [];

  for (let index = 0; index < cells.length; index += 7) {
    const column = cells.slice(index, index + 7);
    const monthStart = column.find((cell) => parseHeatmapDateParts(cell.date).day === 1);

    if (monthStart) {
      const { month } = parseHeatmapDateParts(monthStart.date);
      labels.push({
        name: `${month}月`,
        columnIndex: index / 7,
      });
    }
  }

  return labels;
}

export function getHeatmapLevel(count: number) {
  if (count <= 0) return 0;
  if (count === 1) return 1;
  if (count <= 3) return 2;
  if (count <= 5) return 3;
  return 4;
}
