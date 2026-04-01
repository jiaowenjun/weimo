"use client";

import { X } from "lucide-react";

import { Button } from "@/shared/ui/button";

export function MemoEditorHeaderActions({ onCancel }: { onCancel?: () => void }) {
  if (!onCancel) return null;

  return (
    <div className="flex shrink-0 items-center gap-1">
      <Button
        type="button"
        size="icon"
        variant="ghost"
        aria-label="取消"
        className="h-8 w-8"
        onMouseDown={(event) => event.preventDefault()}
        onClick={onCancel}
      >
        <X className="h-4 w-4" />
      </Button>
    </div>
  );
}
