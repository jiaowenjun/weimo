import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { TagRenameDialog } from "@/features/workspace/tags/components/tag-rename-dialog";

const dialogCalls: Record<string, unknown>[] = [];

vi.mock("@/features/workspace/tags/components/tag-edit-dialog", () => ({
  TagEditDialog: (props: Record<string, unknown>) => {
    dialogCalls.push(props);
    return null;
  },
}));

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  dialogCalls.length = 0;
});

describe("TagRenameDialog", () => {
  it("reuses the shared tag edit dialog contract", () => {
    render(
      <TagRenameDialog
        open
        oldTag="工作"
        draft="  归档/整理  "
        error=""
        saving={false}
        saveDisabled={false}
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
      />,
    );

    expect(dialogCalls).toHaveLength(1);
    expect(dialogCalls[0]).toMatchObject({
      open: true,
      title: "修改标签 #工作",
      draft: "  归档/整理  ",
      excludeTags: ["工作"],
      placeholder: "输入标签名称",
      inputAriaLabel: "标签名称",
      confirmAriaLabel: "确认修改标签",
      error: "",
      submitDisabled: false,
      submitting: false,
    });
  });

  it("forwards disabled and submitting states to the shared dialog", () => {
    render(
      <TagRenameDialog
        open
        oldTag="工作"
        draft="工作"
        error=""
        saving={false}
        saveDisabled
        onOpenChange={() => undefined}
        onDraftChange={() => undefined}
        onSubmit={() => undefined}
      />,
    );

    expect(dialogCalls[0]).toMatchObject({
      submitDisabled: true,
      submitting: false,
    });
  });
});
