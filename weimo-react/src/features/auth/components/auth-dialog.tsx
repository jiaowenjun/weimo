"use client";

import { useId } from "react";

import { LoginForm } from "@/features/auth/components/login-form";
import { RegisterForm } from "@/features/auth/components/register-form";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";

export type AuthMode = "login" | "register";

interface AuthDialogProps {
  mode: AuthMode | null;
  onClose: () => void;
  onModeChange: (mode: AuthMode) => void;
}

export function AuthDialog({
  mode,
  onClose,
  onModeChange,
}: AuthDialogProps) {
  const open = mode !== null;
  const activeMode = mode ?? "login";
  const formIdPrefix = useId();
  const title = activeMode === "login" ? "登录" : "注册";
  const description = activeMode === "login" ? "使用已有账号登录" : "创建新账号";
  const formId = `${formIdPrefix}-${activeMode}-form`;

  function handleOpenChange(nextOpen: boolean) {
    if (!nextOpen) {
      onClose();
    }
  }

  const form =
    activeMode === "login" ? (
      <LoginForm
        formId={formId}
        onRequestRegister={() => onModeChange("register")}
      />
    ) : (
      <RegisterForm
        formId={formId}
        onRequestLogin={() => onModeChange("login")}
      />
    );

  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={handleOpenChange}
      title={title}
      description={description}
      mobileContentClassName="gap-2"
      desktopContentClassName="w-[min(92vw,26rem)]"
      topBarAction={{
        ariaLabel: activeMode === "login" ? "确认登录" : "确认注册",
        form: formId,
        type: "submit",
      }}
    >
      {form}
    </ResponsiveDialog>
  );
}
