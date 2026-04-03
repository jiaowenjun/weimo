"use client";

import { useEffect, useId, useState } from "react";
import { useRouter } from "next/navigation";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { LoaderCircle } from "lucide-react";
import { toast } from "sonner";

import { loginSchema, type LoginFormValues } from "@/features/auth/schemas/login.schema";
import { useLoginMutation } from "@/features/auth/query/use-login-mutation";
import { useSessionStore } from "@/features/auth/store/session.store";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { toUserMessage } from "@/infra/utils/error";

interface LoginFormProps {
  formId?: string;
  onRequestRegister: () => void;
}

export function LoginForm({ formId, onRequestRegister }: LoginFormProps) {
  const router = useRouter();
  const hydrated = useSessionStore((state) => state.hydrated);
  const accessToken = useSessionStore((state) => state.accessToken);
  const loginMutation = useLoginMutation();
  const [fieldError, setFieldError] = useState("");
  const usernameFieldId = useId();
  const passwordFieldId = useId();
  const usernameErrorId = useId();
  const passwordErrorId = useId();

  const form = useForm<LoginFormValues>({
    resolver: zodResolver(loginSchema),
    defaultValues: {
      username: "",
      password: "",
    },
  });

  useEffect(() => {
    if (hydrated && accessToken) {
      router.replace("/me");
    }
  }, [hydrated, accessToken, router]);

  const onSubmit = form.handleSubmit(async (values) => {
    setFieldError("");

    try {
      await loginMutation.mutateAsync(values);
      toast.success("登录成功");
      router.replace("/me");
    } catch (error) {
      setFieldError(toUserMessage(error, "登录失败"));
    }
  });

  return (
    <form id={formId} className="space-y-4" onSubmit={onSubmit}>
      <div className="space-y-2">
        <label className="text-sm font-medium" htmlFor={usernameFieldId}>
          用户名
        </label>
        <Input
          id={usernameFieldId}
          autoFocus
          autoComplete="username"
          aria-invalid={Boolean(form.formState.errors.username)}
          aria-describedby={form.formState.errors.username ? usernameErrorId : undefined}
          {...form.register("username")}
        />
        <p id={usernameErrorId} className="text-sm text-destructive">
          {form.formState.errors.username?.message}
        </p>
      </div>

      <div className="space-y-2">
        <label className="text-sm font-medium" htmlFor={passwordFieldId}>
          密码
        </label>
        <Input
          id={passwordFieldId}
          type="password"
          autoComplete="current-password"
          aria-invalid={Boolean(form.formState.errors.password)}
          aria-describedby={form.formState.errors.password ? passwordErrorId : undefined}
          {...form.register("password")}
        />
        <p id={passwordErrorId} className="text-sm text-destructive">
          {form.formState.errors.password?.message}
        </p>
      </div>

      {fieldError ? (
        <div className="rounded-[1.1rem] border border-destructive/20 bg-destructive/10 px-4 py-3 text-sm text-destructive">
          {fieldError}
        </div>
      ) : null}

      <Button type="submit" className="mt-1 w-full" size="lg" disabled={loginMutation.isPending}>
        {loginMutation.isPending ? (
          <>
            <LoaderCircle className="animate-spin" />
            登录中…
          </>
        ) : (
          "登录"
        )}
      </Button>

      <p className="pt-1 text-center text-sm text-muted-foreground">
        还没有账号？{" "}
        <button
          type="button"
          className="text-primary underline-offset-4 hover:underline"
          onClick={onRequestRegister}
        >
          去注册
        </button>
      </p>
    </form>
  );
}
