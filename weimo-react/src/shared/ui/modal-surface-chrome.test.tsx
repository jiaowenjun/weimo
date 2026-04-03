import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ModalSurfaceChrome } from "@/shared/ui/modal-surface-chrome";

afterEach(() => {
  cleanup();
});

describe("ModalSurfaceChrome", () => {
  it("renders shared top-bar chrome, description, and optional body wrapper", () => {
    const onClose = vi.fn();
    const onAction = vi.fn();

    render(
      <ModalSurfaceChrome
        title={<h1>标题</h1>}
        description={<p>描述</p>}
        onClose={onClose}
        topBarAction={{
          ariaLabel: "确认",
          onAction,
        }}
        bodyClassName="body-shell"
      >
        <div>body</div>
      </ModalSurfaceChrome>,
    );

    fireEvent.click(screen.getByRole("button", { name: "关闭" }));
    fireEvent.click(screen.getByRole("button", { name: "确认" }));

    expect(onClose).toHaveBeenCalledTimes(1);
    expect(onAction).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("heading", { name: "标题" })).toBeInTheDocument();
    expect(screen.getByText("描述")).toBeInTheDocument();
    expect(screen.getByText("body").parentElement).toHaveClass("body-shell");
  });

  it("omits the description block when none is provided", () => {
    render(
      <ModalSurfaceChrome
        title={<h1>标题</h1>}
        onClose={() => undefined}
      >
        <div>body</div>
      </ModalSurfaceChrome>,
    );

    expect(screen.queryByText("描述")).not.toBeInTheDocument();
    expect(screen.getByText("body")).toBeInTheDocument();
  });

  it("omits the close control when onClose is not provided", () => {
    render(
      <ModalSurfaceChrome title={<h1>标题</h1>}>
        <div>body</div>
      </ModalSurfaceChrome>,
    );

    expect(
      screen.queryByRole("button", { name: "关闭" }),
    ).not.toBeInTheDocument();
  });
});
