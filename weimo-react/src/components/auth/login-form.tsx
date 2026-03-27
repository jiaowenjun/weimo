"use client";

import Link from "next/link";
import { useEffect, useId, useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { zodResolver } from "@hookform/resolvers/zod";
import { LoaderCircle } from "lucide-react";
import { toast } from "sonner";

import { AuthPageShell } from "@/components/auth/auth-page-shell";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { toUserMessage } from "@/lib/error";
import { safeRedirectPath } from "@/lib/safe-redirect";
import { useLoginMutation } from "@/hooks/use-weimo-data";
import { useAuthStore } from "@/store/auth-store";

const loginSchema = z.object({
  username: z.string().trim().min(1, "请填写用户名"),
  password: z.string().min(1, "请填写密码"),
});

type LoginFormValues = z.infer<typeof loginSchema>;

export function LoginForm() {
  const router = useRouter();
  const searchParams = useSearchParams();
  const hydrated = useAuthStore((state) => state.hydrated);
  const accessToken = useAuthStore((state) => state.accessToken);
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
      const next = safeRedirectPath(searchParams.get("redirect"));
      toast.success("登录成功");
      router.replace(next ?? "/me");
    } catch (error) {
      setFieldError(toUserMessage(error, "登录失败"));
    }
  });

  return (
    <AuthPageShell title="登录" subtitle="使用已有账号进入笔记工作台。">
      <form className="space-y-5" onSubmit={onSubmit}>
        <div className="space-y-2">
          <label className="text-sm font-medium" htmlFor={usernameFieldId}>
            用户名
          </label>
          <Input
            id={usernameFieldId}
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

        <Button
          type="submit"
          className="w-full"
          size="lg"
          disabled={loginMutation.isPending}
        >
          {loginMutation.isPending ? (
            <>
              <LoaderCircle className="animate-spin" />
              登录中…
            </>
          ) : (
            "登录"
          )}
        </Button>

        <p className="text-center text-sm text-muted-foreground">
          还没有账号？{" "}
          <Link className="text-primary underline-offset-4 hover:underline" href="/register">
            去注册
          </Link>
        </p>
      </form>
    </AuthPageShell>
  );
}
