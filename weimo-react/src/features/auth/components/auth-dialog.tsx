"use client";

import { LoginForm } from "@/features/auth/components/login-form";
import { RegisterForm } from "@/features/auth/components/register-form";
import { ResponsiveDialog } from "@/shared/ui/responsive-dialog";
import {
  desktopSimpleDialogWidthPresets,
  mobileTaskSheetPreset,
} from "@/shared/ui/responsive-surface-presets";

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
  const title = activeMode === "login" ? "登录" : "注册";
  const description = activeMode === "login" ? "使用已有账号登录" : "创建新账号";

  function handleOpenChange(nextOpen: boolean) {
    if (!nextOpen) {
      onClose();
    }
  }

  const form =
    activeMode === "login" ? (
      <LoginForm onRequestRegister={() => onModeChange("register")} />
    ) : (
      <RegisterForm onRequestLogin={() => onModeChange("login")} />
    );

  return (
    <ResponsiveDialog
      open={open}
      onOpenChange={handleOpenChange}
      title={title}
      description={description}
      mobileContentClassName={mobileTaskSheetPreset.contentClassName}
      desktopContentClassName={desktopSimpleDialogWidthPresets.sm}
    >
      {form}
    </ResponsiveDialog>
  );
}
