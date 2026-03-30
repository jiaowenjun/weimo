"use client";

import { apiClient } from "@/infra/http/api-client";
import { mapMemo, mapMemoSearchPage } from "@/features/workspace/memos/lib/memo-mapper";
import type {
  Memo,
  MemoDto,
  MemoFilters,
  MemoId,
  MemoPayload,
  MemoSearchPageDto,
  MemoSearchRequest,
} from "@/features/workspace/model/workspace.types";

function buildMemoSearchPayload(
  filters: MemoFilters,
  cursor?: string | null,
  pageSize?: number,
) {
  const payload: MemoSearchRequest = {};

  if (filters.tag?.trim()) {
    payload.tag = filters.tag;
  }

  if (filters.created_at) {
    payload.created_at = filters.created_at;
  }

  if (filters.text?.contains.trim()) {
    payload.text = { contains: filters.text.contains.trim() };
  }

  if (cursor) {
    payload.cursor = cursor;
  }

  if (typeof pageSize === "number") {
    payload.page_size = pageSize;
  }

  return payload;
}

export const memoService = {
  async search(filters: MemoFilters = {}, cursor?: string | null, pageSize?: number) {
    const payload = buildMemoSearchPayload(filters, cursor, pageSize);
    const { data } = await apiClient.post<MemoSearchPageDto>("/memo/search", payload);
    return mapMemoSearchPage(data);
  },
  async getOne(id: MemoId) {
    const { data } = await apiClient.get<MemoDto>(`/memo/${id}`);
    return mapMemo(data);
  },
  async getMany(ids: MemoId[]) {
    if (ids.length === 0) return [] as Memo[];
    const { data } = await apiClient.post<MemoDto[]>("/memo/batch", ids);
    return data.map(mapMemo).sort((left, right) => right.id - left.id);
  },
  async create(payload: MemoPayload) {
    const { data } = await apiClient.post<MemoId>("/memo", payload);
    return data;
  },
  async update(id: MemoId, payload: MemoPayload) {
    const { data } = await apiClient.put<MemoId>(`/memo/${id}`, payload);
    return data;
  },
  async remove(id: MemoId) {
    const { data } = await apiClient.delete<MemoId>(`/memo/${id}`);
    return data;
  },
};
