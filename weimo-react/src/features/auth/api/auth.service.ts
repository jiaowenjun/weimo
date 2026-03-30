"use client";

import { authClient } from "@/infra/http/auth-client";
import type {
  TokenDto,
  UserCreateInput,
  UserLoginInput,
  UserProfile,
} from "@/features/auth/model/auth.types";
import { apiClient } from "@/infra/http/api-client";

export async function registerUser(input: UserCreateInput) {
  const { data } = await authClient.post<UserProfile>("/auth/register", input);
  return data;
}

export async function loginUser(input: UserLoginInput) {
  const { data } = await authClient.post<TokenDto>("/auth/login", input);
  return data.token;
}

export async function getCurrentUser() {
  const { data } = await apiClient.get<UserProfile>("/me");
  return data;
}

let refreshPromise: Promise<string | null> | null = null;

export async function refreshAccessToken() {
  if (!refreshPromise) {
    refreshPromise = authClient
      .post<TokenDto>("/auth/refresh")
      .then((response) => response.data.token)
      .catch(() => null)
      .finally(() => {
        refreshPromise = null;
      });
  }

  return refreshPromise;
}
