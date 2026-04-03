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
      form?: string;
      type?: string;
    };
    children: ReactNode;
  }) =>
    open ? (
      <section>
        <h1>{title}</h1>
        {description ? <p>{description}</p> : null}
        {topBarAction ? (
          <div data-form={topBarAction.form} data-type={topBarAction.type}>
            {topBarAction.ariaLabel}
          </div>
        ) : null}
        {children}
      </section>
    ) : null,
}));

vi.mock("@/features/auth/components/login-form", () => ({
  LoginForm: ({
    formId,
    onRequestRegister,
  }: {
    formId?: string;
    onRequestRegister: () => void;
  }) => (
    <button type="button" onClick={onRequestRegister}>
      {formId ? `mock-login-form:${formId}` : "mock-login-form"}
    </button>
  ),
}));

afterEach(() => {
  cleanup();
});

vi.mock("@/features/auth/components/register-form", () => ({
  RegisterForm: ({
    formId,
    onRequestLogin,
  }: {
    formId?: string;
    onRequestLogin: () => void;
  }) => (
    <button type="button" onClick={onRequestLogin}>
      {formId ? `mock-register-form:${formId}` : "mock-register-form"}
    </button>
  ),
}));

describe("AuthDialog", () => {
  it("renders the login form by default", () => {
    render(<AuthDialog mode="login" onClose={() => undefined} onModeChange={() => undefined} />);

    expect(screen.getByRole("heading", { name: "登录" })).toBeInTheDocument();
    expect(screen.getByText("使用已有账号登录")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /mock-login-form:/ })).toBeInTheDocument();
    expect(screen.getByText("确认登录")).toBeInTheDocument();
  });

  it("switches to register mode through the form callback", () => {
    const onModeChange = vi.fn();

    render(<AuthDialog mode="login" onClose={() => undefined} onModeChange={onModeChange} />);
    fireEvent.click(screen.getByRole("button", { name: /mock-login-form:/ }));

    expect(onModeChange).toHaveBeenCalledWith("register");
  });

  it("renders nothing when closed", () => {
    const { container } = render(
      <AuthDialog mode={null} onClose={() => undefined} onModeChange={() => undefined} />,
    );

    expect(container).toBeEmptyDOMElement();
  });
});
