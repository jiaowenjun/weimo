"use client";

import axios from "axios";

import { API_BASE_URL } from "@/lib/constants";
import type { Token, User, UserCreate, UserLogin } from "@/lib/types";

export const authClient = axios.create({
  baseURL: API_BASE_URL,
  withCredentials: true,
});

export async function registerUser(input: UserCreate) {
  const { data } = await authClient.post<User>("/auth/register", input);
  return data;
}

export async function loginUser(input: UserLogin) {
  const { data } = await authClient.post<Token>("/auth/login", input);
  return data.token;
}

let refreshPromise: Promise<string | null> | null = null;

export async function refreshAccessToken() {
  if (!refreshPromise) {
    refreshPromise = authClient
      .post<Token>("/auth/refresh")
      .then((response) => response.data.token)
      .catch(() => null)
      .finally(() => {
        refreshPromise = null;
      });
  }

  return refreshPromise;
}
