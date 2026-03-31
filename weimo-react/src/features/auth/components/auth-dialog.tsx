"use client";

import { LoginForm } from "@/features/auth/components/login-form";
import { RegisterForm } from "@/features/auth/components/register-form";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/shared/ui/dialog";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";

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
  const { prefersTouchSurface } = useDeviceCapabilities();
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

  if (prefersTouchSurface) {
    return (
      <ResponsiveBottomSheet open={open} onOpenChange={handleOpenChange} title={title}>
        <p className="text-lg font-semibold tracking-[-0.03em] text-foreground">{title}</p>
        <div className="mt-4">{form}</div>
      </ResponsiveBottomSheet>
    );
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent className="w-[min(92vw,26rem)]">
        <DialogTitle className="text-xl font-semibold tracking-[-0.03em]">
          {title}
        </DialogTitle>
        <DialogDescription className="sr-only">{description}</DialogDescription>
        {form}
      </DialogContent>
    </Dialog>
  );
}
