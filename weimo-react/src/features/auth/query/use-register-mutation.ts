"use client";

import { useMutation } from "@tanstack/react-query";

import { registerUser } from "@/features/auth/api/auth.service";
import type { UserCreateInput } from "@/features/auth/model/auth.types";

export function useRegisterMutation() {
  return useMutation({
    mutationFn: (input: UserCreateInput) => registerUser(input),
  });
}
