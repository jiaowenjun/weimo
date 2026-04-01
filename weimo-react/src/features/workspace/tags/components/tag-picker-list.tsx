"use client";

import { TagRow } from "@/features/workspace/tags/components/tag-row";

interface TagPickerListProps {
  tags: string[];
  excludeSet: ReadonlySet<string>;
  onPickTag: (tag: string) => void;
}

export function TagPickerList({
  tags,
  excludeSet,
  onPickTag,
}: TagPickerListProps) {
  return (
    <div className="min-w-0 space-y-0.5">
      {tags.map((tag) => {
        const excluded = excludeSet.has(tag);

        return (
          <TagRow
            key={tag}
            label={tag}
            state={excluded ? "disabled" : "default"}
            hasChildren={false}
            onSelect={() => {
              if (!excluded) {
                onPickTag(tag);
              }
            }}
          />
        );
      })}
    </div>
  );
}
