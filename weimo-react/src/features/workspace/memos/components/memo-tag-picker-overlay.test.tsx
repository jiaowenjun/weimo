import type { ReactNode } from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MemoTagPickerOverlay } from "@/features/workspace/memos/components/memo-tag-picker-overlay";
import type { MemoTagPickerState } from "@/features/workspace/memos/hooks/use-memo-tag-picker-state";

const mockUseDeviceCapabilities = vi.fn();
const surfaceCalls: Record<string, unknown>[] = [];
const contentCalls: Record<string, unknown>[] = [];

interface MockResponsiveAnchoredSurfaceProps {
  anchor: ReactNode;
  open: boolean;
  children: ReactNode;
}

vi.mock("@/shared/hooks/use-device-capabilities", () => ({
  useDeviceCapabilities: () => mockUseDeviceCapabilities(),
}));

vi.mock("@/shared/ui/responsive-anchored-surface", () => ({
  ResponsiveAnchoredSurface: (
    props: Record<string, unknown> & MockResponsiveAnchoredSurfaceProps,
  ) => {
    surfaceCalls.push(props);
    return (
      <section>
        {props.anchor}
        {props.open ? props.children : null}
      </section>
    );
  },
}));

vi.mock("@/features/workspace/memos/components/memo-tag-picker-content", () => ({
  MemoTagPickerContent: (props: Record<string, unknown> & { title: ReactNode }) => {
    contentCalls.push(props);
    return (
      <div data-testid="memo-tag-picker-content">
        <div data-testid="memo-tag-picker-title">{props.title}</div>
      </div>
    );
  },
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  surfaceCalls.length = 0;
  contentCalls.length = 0;
});

function buildState(overrides: Partial<MemoTagPickerState> = {}): MemoTagPickerState {
  return {
    pickerOpen: true,
    pickerMode: { kind: "replace", oldTag: "工作" },
    newTagInput: "  新标签  ",
    excludeTags: ["生活"],
    openPicker: () => undefined,
    closePicker: () => undefined,
    handlePickerOpenChange: () => undefined,
    handlePickTag: () => undefined,
    setNewTagInput: () => undefined,
    ...overrides,
  };
}

describe("MemoTagPickerOverlay", () => {
  it("uses popover presentation on desktop while preserving anchored presets", () => {
    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: false,
    });

    render(
      <MemoTagPickerOverlay
        anchor={<button type="button">添加标签</button>}
        state={buildState()}
      />,
    );

    expect(screen.getByRole("button", { name: "添加标签" })).toBeInTheDocument();
    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      open: true,
      title: "修改旧标签 #工作",
      surfacePreset: expect.objectContaining({
        desktopAlign: "start",
        desktopSide: "top",
        mobileMaxHeight: 320,
      }),
    });
    expect(
      String(
        (
          surfaceCalls[0].surfacePreset as {
            desktopContentClassName: string;
          }
        ).desktopContentClassName,
      ),
    ).toContain("max-h-[min(50dvh,22rem)]");

    expect(contentCalls).toHaveLength(1);
    expect(contentCalls[0]).toMatchObject({
      presentation: "popover",
      newTagInput: "  新标签  ",
      excludeTags: ["生活"],
    });
    expect(screen.getByTestId("memo-tag-picker-title")).toHaveTextContent("修改标签 #工作");
  });

  it("uses modal presentation on touch surfaces and forwards trimmed top-bar actions", () => {
    const handlePickTag = vi.fn();

    mockUseDeviceCapabilities.mockReturnValue({
      prefersTouchSurface: true,
    });

    render(
      <MemoTagPickerOverlay
        anchor={<button type="button">添加标签</button>}
        state={buildState({
          pickerMode: { kind: "add" },
          newTagInput: "  触控标签  ",
          handlePickTag,
        })}
      />,
    );

    expect(surfaceCalls).toHaveLength(1);
    expect(surfaceCalls[0]).toMatchObject({
      title: "添加新标签",
      surfacePreset: expect.objectContaining({
        mobileContentClassName: "gap-2",
      }),
    });
    expect(
      (
        surfaceCalls[0].mobileTopBarAction as {
          disabled: boolean;
        }
      ).disabled,
    ).toBe(false);
    expect(contentCalls[0]).toMatchObject({
      presentation: "modal",
    });
    expect(screen.getByTestId("memo-tag-picker-title")).toHaveTextContent("添加新标签");

    (
      surfaceCalls[0].mobileTopBarAction as {
        disabled: boolean;
        onAction: () => void;
      }
    ).onAction();

    expect(handlePickTag).toHaveBeenCalledWith("触控标签");
  });
});
