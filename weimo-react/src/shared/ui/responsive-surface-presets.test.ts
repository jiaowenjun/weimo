import { describe, expect, it } from "vitest";

import {
  anchoredPickerSurfacePreset,
  authDialogSurfacePreset,
  deleteDialogSurfacePreset,
  filterDialogSurfacePreset,
  mobileTaskSheetContentClassName,
  tagEditDialogSurfacePreset,
} from "@/shared/ui/responsive-surface-presets";

describe("responsiveSurfacePresets", () => {
  it("keeps dialog presets on structured task-surface contracts", () => {
    expect(authDialogSurfacePreset.mobileContentClassName).toBe(
      mobileTaskSheetContentClassName,
    );
    expect(authDialogSurfacePreset.desktopContentClassName).toContain("26rem");
    expect(deleteDialogSurfacePreset.desktopContentClassName).toContain("28rem");
    expect(filterDialogSurfacePreset.desktopContentClassName).toContain("gap-4");
    expect(tagEditDialogSurfacePreset.desktopContentClassName).toContain(
      "max-h-[min(50dvh,26rem,calc(100dvh-2rem))]",
    );
  });

  it("keeps anchored picker presets on structured mobile and desktop contracts", () => {
    expect(anchoredPickerSurfacePreset.mobileMaxHeight).toBe(320);
    expect(anchoredPickerSurfacePreset.mobileContentClassName).toBe(
      mobileTaskSheetContentClassName,
    );
    expect(anchoredPickerSurfacePreset.desktopContentClassName).toContain(
      "max-h-[min(50dvh,22rem)]",
    );
    expect(anchoredPickerSurfacePreset.desktopAlign).toBe("start");
    expect(anchoredPickerSurfacePreset.desktopSide).toBe("top");
  });
});
