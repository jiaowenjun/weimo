import type { Stats } from "@/features/workspace/model/workspace.types";

export function formatMemoTimestamp(input: string) {
  const date = new Date(input);
  if (Number.isNaN(date.getTime())) return "";

  return date.toLocaleString("zh-CN", {
    year: "numeric",
    month: "long",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
}

export function getWordCountDisplay(wordCount: Stats["word_count"]) {
  if (wordCount < 1_000) {
    return { value: wordCount, unit: "字" };
  }

  if (wordCount < 10_000) {
    return { value: (wordCount / 1_000).toFixed(1), unit: "千字" };
  }

  return { value: (wordCount / 10_000).toFixed(1), unit: "万字" };
}
