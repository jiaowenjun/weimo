"use client";

import axios from "axios";

import { API_BASE_URL } from "@/lib/constants";
import { refreshAccessToken } from "@/lib/api/auth";
import { useAuthStore } from "@/store/auth-store";

export const apiClient = axios.create({
  baseURL: API_BASE_URL,
  withCredentials: true,
});

apiClient.interceptors.request.use((config) => {
  const token = useAuthStore.getState().accessToken;
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }

  return config;
});

apiClient.interceptors.response.use(
  (response) => response,
  async (error) => {
    const originalRequest = error.config as
      | (typeof error.config & { _retry?: boolean })
      | undefined;

    if (
      error.response?.status !== 401 ||
      !originalRequest ||
      originalRequest._retry ||
      String(originalRequest.url).includes("/auth/refresh")
    ) {
      return Promise.reject(error);
    }

    originalRequest._retry = true;

    const refreshedToken = await refreshAccessToken();
    if (!refreshedToken) {
      useAuthStore.getState().clearAuth();
      return Promise.reject(error);
    }

    useAuthStore.getState().setAccessToken(refreshedToken);
    originalRequest.headers = originalRequest.headers ?? {};
    originalRequest.headers.Authorization = `Bearer ${refreshedToken}`;
    return apiClient(originalRequest);
  },
);
