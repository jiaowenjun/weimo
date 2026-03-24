"use client";

import { apiClient } from "@/lib/api/client";
import { mapMemo } from "@/lib/memo";
import type { Memo, MemoDto, MemoId, MemoPayload, Stats, TagTree, User } from "@/lib/types";

export async function getMe() {
  const { data } = await apiClient.get<User>("/me");
  return data;
}

export async function getStats() {
  const { data } = await apiClient.get<Stats>("/me/stats");
  return data;
}

export async function getTagTree() {
  const { data } = await apiClient.get<TagTree>("/tag/meta");
  return data;
}

export async function getMemoIds(tag: string) {
  const safeTag = tag.replaceAll("/", "|");
  const query = safeTag ? `?tag=${encodeURIComponent(safeTag)}` : "";
  const { data } = await apiClient.get<MemoId[]>(`/memo/ids${query}`);
  return [...data].sort((left, right) => right - left);
}

export async function getMemo(id: MemoId) {
  const { data } = await apiClient.get<MemoDto>(`/memo/${id}`);
  return mapMemo(data);
}

export async function createMemo(payload: MemoPayload) {
  const { data } = await apiClient.post<MemoId>("/memo", payload);
  return data;
}

export async function updateMemo(id: MemoId, payload: MemoPayload) {
  const { data } = await apiClient.put<MemoId>(`/memo/${id}`, payload);
  return data;
}

export async function deleteMemo(id: MemoId) {
  const { data } = await apiClient.delete<MemoId>(`/memo/${id}`);
  return data;
}

export async function getMemos(ids: MemoId[]) {
  if (ids.length === 0) return [] as Memo[];
  const { data } = await apiClient.post<MemoDto[]>("/memo/batch", ids);
  return data.map(mapMemo).sort((left, right) => right.id - left.id);
}
