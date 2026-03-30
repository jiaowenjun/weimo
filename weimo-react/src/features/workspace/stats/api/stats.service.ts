"use client";

import { apiClient } from "@/infra/http/api-client";
import type { Stats } from "@/features/workspace/model/workspace.types";

export async function getWorkspaceStats() {
  const { data } = await apiClient.get<Stats>("/me/stats");
  return data;
}
