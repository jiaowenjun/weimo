import { describe, expect, it } from "vitest";

import {
  editorOverlaySurfacePreset,
  editorOverlaySurfacePresets,
  resolveEditorViewportHeightClass,
} from "@/shared/ui/editor-surface-presets";

describe("editorSurfacePresets", () => {
  it("keeps editor overlay shell sizing in the shared preset", () => {
    expect(editorOverlaySurfacePreset.mobileContentClassName).toContain("pt-2");
    expect(editorOverlaySurfacePreset.mobileContentClassName).toContain("pb-4");
    expect(editorOverlaySurfacePreset.desktopContentClassName).toContain(
      "max-h-[calc(100dvh-1rem)]",
    );
    expect(editorOverlaySurfacePreset.desktopContentClassName).toContain(
      "w-[min(calc(100vw-1rem),44rem)]",
    );
    expect(editorOverlaySurfacePresets.compact.desktopContentClassName).toContain(
      "max-lg:max-h-[52dvh]",
    );
  });

  it("resolves inline composer viewport height from control visibility", () => {
    expect(resolveEditorViewportHeightClass("composer-inline", false)).toBe(
      "min-h-[44px]",
    );
    expect(resolveEditorViewportHeightClass("composer-inline", true)).toBe(
      "min-h-[120px] max-h-[min(42dvh,22rem)]",
    );
  });

  it("keeps dialog and editor viewport sizing in shared presets", () => {
    expect(resolveEditorViewportHeightClass("composer-dialog", true)).toBe(
      "min-h-[160px] max-h-[min(55dvh,30rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]",
    );
    expect(resolveEditorViewportHeightClass("editor", false)).toBe(
      "min-h-[220px] max-h-[min(60dvh,34rem)] max-lg:min-h-[100px] max-lg:max-h-[min(28dvh,14rem)]",
    );
  });
});
