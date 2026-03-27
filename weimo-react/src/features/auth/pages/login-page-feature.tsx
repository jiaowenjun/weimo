import { Suspense } from "react";

import { LoginForm } from "@/features/auth/components/login-form";

export function LoginPageFeature() {
  return (
    <Suspense fallback={null}>
      <LoginForm />
    </Suspense>
  );
}
