import type {
  Memo,
  MemoDto,
  MemoPayload,
  MemoSearchPage,
  MemoSearchPageDto,
  MemoUtcArray,
  Stats,
} from "@/lib/types";

function isLeapYear(year: number) {
  if (year % 400 === 0) return true;
  if (year % 100 === 0) return false;
  return year % 4 === 0;
}

function ordinalToMonthDay(year: number, ordinalDay: number) {
  const monthDays = [
    31,
    isLeapYear(year) ? 29 : 28,
    31,
    30,
    31,
    30,
    31,
    31,
    30,
    31,
    30,
    31,
  ];

  let remaining = ordinalDay;
  for (const [monthIndex, days] of monthDays.entries()) {
    if (remaining <= days) {
      return { monthIndex, day: remaining };
    }
    remaining -= days;
  }

  return null;
}

export function memoUtcArrayToIso(input: MemoUtcArray | number[]) {
  if (!Array.isArray(input)) return null;

  const year = input[0];
  const ordinalDay = input[1];
  const hour = input[2];
  const minute = input[3];
  const second = input[4];
  const nanosecond = input[5];
  const offsetHour = input[6] ?? 0;
  const offsetMinute = input[7] ?? 0;
  const offsetSecond = input[8] ?? 0;

  const allNumbers = [
    year,
    ordinalDay,
    hour,
    minute,
    second,
    nanosecond,
    offsetHour,
    offsetMinute,
    offsetSecond,
  ].every((value) => typeof value === "number" && Number.isFinite(value));

  if (!allNumbers) return null;

  const monthDay = ordinalToMonthDay(year, ordinalDay);
  if (!monthDay) return null;

  const milliseconds = Math.floor(nanosecond / 1_000_000);
  const utcMilliseconds = Date.UTC(
    year,
    monthDay.monthIndex,
    monthDay.day,
    hour,
    minute,
    second,
    milliseconds,
  );
  const offsetSeconds = offsetHour * 3600 + offsetMinute * 60 + offsetSecond;
  const date = new Date(utcMilliseconds - offsetSeconds * 1000);

  if (Number.isNaN(date.getTime())) return null;
  return date.toISOString();
}

export function mapMemo(dto: MemoDto): Memo {
  return {
    id: dto.id,
    createdAt: memoUtcArrayToIso(dto.ct_utc) ?? "",
    updatedAt: memoUtcArrayToIso(dto.mt_utc) ?? "",
    tags: dto.tags,
    content: dto.content,
  };
}

export function mapMemoSearchPage(dto: MemoSearchPageDto): MemoSearchPage {
  return {
    items: dto.items.map(mapMemo),
    nextCursor: dto.next_cursor,
    hasMore: dto.has_more,
    totalCount: dto.total_count,
  };
}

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

export function appendTagsToContent(content: string, tags: string[]) {
  const suffix = tags.map((tag) => `#${tag}`).join(" ");
  return suffix ? `${content.trim()}\n\n${suffix}` : content.trim();
}

export function parseMemoEditorContent(content: string): MemoPayload {
  const lines = content.trim().split("\n");
  const lastLine = lines.at(-1) ?? "";
  const tagRegex = /#(\S+)/g;
  const tags: string[] = [];

  let match: RegExpExecArray | null;
  while ((match = tagRegex.exec(lastLine)) !== null) {
    const tag = match[1];
    if (tag) tags.push(tag);
  }

  if (tags.length > 0) {
    lines.pop();
    return {
      content: lines.join("\n").trim(),
      tags,
    };
  }

  return {
    content: content.trim(),
    tags: ["无"],
  };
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
