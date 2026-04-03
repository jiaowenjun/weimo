import type { ReactNode } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { AuthDialog } from "@/features/auth/components/auth-dialog";

vi.mock("@/shared/ui/responsive-dialog", () => ({
  ResponsiveDialog: ({
    open,
    title,
    description,
    topBarAction,
    children,
  }: {
    open: boolean;
    title: string;
    description?: string;
    topBarAction?: {
      ariaLabel: string;
    };
    children: ReactNode;
  }) =>
    open ? (
      <section>
        <h1>{title}</h1>
        {description ? <p>{description}</p> : null}
        {topBarAction ? <div>{topBarAction.ariaLabel}</div> : null}
        {children}
      </section>
    ) : null,
}));

vi.mock("@/features/auth/components/login-form", () => ({
  LoginForm: ({ onRequestRegister }: { onRequestRegister: () => void }) => (
    <button type="button" onClick={onRequestRegister}>
      mock-login-form
    </button>
  ),
}));

afterEach(() => {
  cleanup();
});

vi.mock("@/features/auth/components/register-form", () => ({
  RegisterForm: ({ onRequestLogin }: { onRequestLogin: () => void }) => (
    <button type="button" onClick={onRequestLogin}>
      mock-register-form
    </button>
  ),
}));

describe("AuthDialog", () => {
  it("renders the login form by default", () => {
    render(<AuthDialog mode="login" onClose={() => undefined} onModeChange={() => undefined} />);

    expect(screen.getByRole("heading", { name: "登录" })).toBeInTheDocument();
    expect(screen.getByText("使用已有账号登录")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "mock-login-form" })).toBeInTheDocument();
    expect(screen.queryByText("确认登录")).not.toBeInTheDocument();
    expect(screen.queryByText("确认注册")).not.toBeInTheDocument();
  });

  it("switches to register mode through the form callback", () => {
    const onModeChange = vi.fn();

    render(<AuthDialog mode="login" onClose={() => undefined} onModeChange={onModeChange} />);
    fireEvent.click(screen.getByRole("button", { name: "mock-login-form" }));

    expect(onModeChange).toHaveBeenCalledWith("register");
  });

  it("renders nothing when closed", () => {
    const { container } = render(
      <AuthDialog mode={null} onClose={() => undefined} onModeChange={() => undefined} />,
    );

    expect(container).toBeEmptyDOMElement();
  });
});
