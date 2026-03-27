"use client";

import { apiClient } from "@/lib/api/client";
import { mapMemo, mapMemoSearchPage } from "@/lib/memo";
import type {
  Memo,
  MemoDto,
  MemoId,
  MemoPayload,
  MemoSearchPage,
  MemoSearchPageDto,
  MemoSearchRequest,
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

function buildMemoSearchPayload(
  search: MemoSearchQuery,
  cursor?: string | null,
  pageSize?: number,
) {
  const payload: MemoSearchRequest = {};

  if (search.tag?.trim()) {
    payload.tag = search.tag;
  }

  if (search.created_at) {
    payload.created_at = search.created_at;
  }

  if (search.text?.contains.trim()) {
    payload.text = { contains: search.text.contains.trim() };
  }

  if (cursor) {
    payload.cursor = cursor;
  }

  if (typeof pageSize === "number") {
    payload.page_size = pageSize;
  }

  return payload;
}

export async function searchMemos(
  search: MemoSearchQuery = {},
  cursor?: string | null,
  pageSize?: number,
) {
  const payload = buildMemoSearchPayload(search, cursor, pageSize);
  const { data } = await apiClient.post<MemoSearchPageDto>("/memo/search", payload);
  return mapMemoSearchPage(data);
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
