"use client";

import { apiClient } from "@/lib/http/client";
import type { TagTree } from "@/features/workspace/model/workspace.types";

export async function getTagTree() {
  const { data } = await apiClient.get<TagTree>("/tag/meta");
  return data;
}
