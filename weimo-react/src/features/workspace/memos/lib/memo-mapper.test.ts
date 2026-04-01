import { describe, expect, it } from "vitest";

import {
  appendTagsToContent,
  memoUtcArrayToIso,
  parseMemoEditorContent,
} from "@/features/workspace/memos/lib/memo-mapper";

describe("memo-mapper", () => {
  it("converts utc arrays to iso timestamps", () => {
    expect(
      memoUtcArrayToIso([2026, 90, 8, 30, 0, 0, 0, 0, 0]),
    ).toBe("2026-03-31T08:30:00.000Z");
  });

  it("returns null for invalid utc arrays", () => {
    expect(memoUtcArrayToIso([2026, 400, 8, 30, 0, 0])).toBeNull();
    expect(memoUtcArrayToIso([2026, Number.NaN, 8, 30, 0, 0])).toBeNull();
  });

  it("appends tags as a markdown suffix", () => {
    expect(appendTagsToContent("记录一下", ["工作", "项目/重构"])).toBe(
      "记录一下\n\n#工作 #项目/重构",
    );
  });

  it("parses trailing tag lines from editor content", () => {
    expect(parseMemoEditorContent("今天进展不错\n#工作 #项目/重构")).toEqual({
      content: "今天进展不错",
      tags: ["工作", "项目/重构"],
    });
  });

  it("falls back to the default tag when there is no trailing tag line", () => {
    expect(parseMemoEditorContent("只有正文")).toEqual({
      content: "只有正文",
      tags: ["无"],
    });
  });
});
