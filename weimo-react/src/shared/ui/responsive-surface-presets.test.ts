import { describe, expect, it } from "vitest";

import {
  authDialogSurfacePreset,
  deleteDialogSurfacePreset,
  filterDialogSurfacePreset,
  mobileTaskSheetContentClassName,
  tagPickerDialogSurfacePreset,
} from "@/shared/ui/responsive-surface-presets";

describe("responsiveSurfacePresets", () => {
  it("keeps dialog presets on structured task-surface contracts", () => {
    expect(authDialogSurfacePreset.mobileContentClassName).toBe(
      mobileTaskSheetContentClassName,
    );
    expect(authDialogSurfacePreset.desktopContentClassName).toContain("26rem");
    expect(deleteDialogSurfacePreset.desktopContentClassName).toContain("28rem");
    expect(filterDialogSurfacePreset.desktopContentClassName).toContain("gap-4");
    expect(tagPickerDialogSurfacePreset.mobileMaxHeight).toBe(480);
    expect(tagPickerDialogSurfacePreset.desktopContentClassName).toContain(
      "max-h-[min(50dvh,26rem,calc(100dvh-2rem))]",
    );
  });
});
