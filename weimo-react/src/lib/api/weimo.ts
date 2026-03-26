"use client";

import { apiClient } from "@/lib/api/client";
import { mapMemo } from "@/lib/memo";
import type {
  Memo,
  MemoDto,
  MemoId,
  MemoPayload,
  MemoSearchQuery,
  Stats,
  TagTree,
  User,
} from "@/lib/types";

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

export async function getMemoIds(search: MemoSearchQuery = {}) {
  const payload: MemoSearchQuery = {};

  if (search.tag?.trim()) {
    payload.tag = search.tag;
  }

  if (search.created_at) {
    payload.created_at = search.created_at;
  }

  if (search.text?.contains.trim()) {
    payload.text = { contains: search.text.contains.trim() };
  }

  const { data } = await apiClient.post<MemoId[]>("/memo/search", payload);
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
