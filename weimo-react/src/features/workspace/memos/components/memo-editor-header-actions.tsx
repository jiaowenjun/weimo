"use client";

import { Check, X } from "lucide-react";

import { Button } from "@/shared/ui/button";

export function MemoEditorHeaderActions({
  onCancel,
  onSave,
  saving,
  saveAriaLabel,
}: {
  onCancel?: () => void;
  onSave: () => void;
  saving: boolean;
  saveAriaLabel: string;
}) {
  return (
    <div className="flex shrink-0 items-center gap-1">
      {onCancel ? (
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
      ) : null}
      <Button
        type="button"
        size="icon"
        aria-label={saveAriaLabel}
        className="h-8 w-8 shadow-[0_16px_40px_-24px_rgba(153,81,31,0.62)]"
        onMouseDown={(event) => event.preventDefault()}
        onClick={onSave}
        disabled={saving}
      >
        <Check className="h-4 w-4" />
      </Button>
    </div>
  );
}
