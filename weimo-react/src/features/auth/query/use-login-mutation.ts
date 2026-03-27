"use client";

import { useMutation, useQueryClient } from "@tanstack/react-query";

import type { UserLoginInput } from "@/features/auth/model/auth.types";
import { loginUser } from "@/features/auth/api/auth.service";
import { useSessionStore } from "@/features/auth/store/session.store";

export function useLoginMutation() {
  const queryClient = useQueryClient();
  const setSession = useSessionStore((state) => state.setSession);

  return useMutation({
    mutationFn: (input: UserLoginInput) => loginUser(input),
    onSuccess: (token) => {
      setSession(token);
      queryClient.invalidateQueries();
    },
  });
}
