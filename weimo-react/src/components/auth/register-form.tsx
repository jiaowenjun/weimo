"use client";

import Link from "next/link";
import { useEffect, useId, useState } from "react";
import { useRouter } from "next/navigation";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { zodResolver } from "@hookform/resolvers/zod";
import { LoaderCircle } from "lucide-react";
import { toast } from "sonner";

import { AuthPageShell } from "@/components/auth/auth-page-shell";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { toUserMessage } from "@/lib/error";
import { useLoginMutation, useRegisterMutation } from "@/hooks/use-weimo-data";
import { useAuthStore } from "@/store/auth-store";

const registerSchema = z.object({
  username: z.string().trim().min(1, "请填写用户名"),
  nickname: z.string().trim().optional(),
  password: z.string().min(1, "请填写密码"),
});

type RegisterFormValues = z.infer<typeof registerSchema>;

export function RegisterForm() {
  const router = useRouter();
  const hydrated = useAuthStore((state) => state.hydrated);
  const accessToken = useAuthStore((state) => state.accessToken);
  const registerMutation = useRegisterMutation();
  const loginMutation = useLoginMutation();
  const [fieldError, setFieldError] = useState("");
  const usernameFieldId = useId();
  const nicknameFieldId = useId();
  const passwordFieldId = useId();
  const usernameErrorId = useId();
  const passwordErrorId = useId();

  const form = useForm<RegisterFormValues>({
    resolver: zodResolver(registerSchema),
    defaultValues: {
      username: "",
      nickname: "",
      password: "",
    },
  });

  useEffect(() => {
    if (hydrated && accessToken) {
      router.replace("/me");
    }
  }, [hydrated, accessToken, router]);

  const isPending = registerMutation.isPending || loginMutation.isPending;

  const onSubmit = form.handleSubmit(async (values) => {
    setFieldError("");

    try {
      await registerMutation.mutateAsync({
        username: values.username.trim(),
        nickname: values.nickname?.trim() || undefined,
        password: values.password,
      });
      await loginMutation.mutateAsync({
        username: values.username.trim(),
        password: values.password,
      });
      toast.success("注册成功");
      router.replace("/me");
    } catch (error) {
      setFieldError(toUserMessage(error, "注册失败"));
    }
  });

  return (
    <AuthPageShell title="注册" subtitle="创建账号后会自动登录并进入应用。">
      <form className="space-y-4" onSubmit={onSubmit}>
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
          <label className="text-sm font-medium" htmlFor={nicknameFieldId}>
            昵称（可选）
          </label>
          <Input id={nicknameFieldId} autoComplete="nickname" {...form.register("nickname")} />
        </div>

        <div className="space-y-2">
          <label className="text-sm font-medium" htmlFor={passwordFieldId}>
            密码
          </label>
          <Input
            id={passwordFieldId}
            type="password"
            autoComplete="new-password"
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

        <Button type="submit" className="mt-1 w-full" size="lg" disabled={isPending}>
          {isPending ? (
            <>
              <LoaderCircle className="animate-spin" />
              提交中…
            </>
          ) : (
            "注册并登录"
          )}
        </Button>

        <p className="pt-1 text-center text-sm text-muted-foreground">
          已有账号？{" "}
          <Link className="text-primary underline-offset-4 hover:underline" href="/login">
            去登录
          </Link>
        </p>
      </form>
    </AuthPageShell>
  );
}
