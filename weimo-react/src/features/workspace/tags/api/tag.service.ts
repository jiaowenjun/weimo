"use client";

import { apiClient } from "@/infra/http/api-client";
import type { TagTree } from "@/features/workspace/model/workspace.types";

export async function getTagTree() {
  const { data } = await apiClient.get<TagTree>("/tag/meta");
  return data;
}

export async function renameTag(oldTag: string, newTag: string) {
  const encodedTag = encodeURIComponent(oldTag.replaceAll("/", "|"));
  const { data } = await apiClient.put<string>(
    `/tag/${encodedTag}`,
    JSON.stringify(newTag),
    {
      headers: {
        "Content-Type": "application/json",
      },
    },
  );
  return data;
}
