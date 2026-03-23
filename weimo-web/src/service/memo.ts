import type { MemoDto, MemoID, MemoCreate } from '@/types/memo'
import { Memo } from '@/types/memo'
import { apiClient } from './client'
import { memoUtcArrayToIso } from '@/utils/memoTime'
import { devDebug } from '@/utils/devLog'

/**
 * 获取某个标签下的所有笔记ID
 * @param tag 标签名，空字符串表示无标签
 * @returns 笔记ID数组，失败返回空数组
 */
const getMemoIds = async (tag: string): Promise<MemoID[]> => {
  tag = tag.replace(/\//g, '|')
  devDebug(`[getMemoIds] 获取 ${tag} 笔记 ID 列表`)

  const url = tag ? `/memo/ids?tag=${tag}` : `/memo/ids`
  devDebug(`[getMemoIds] 请求 ${url}`)
  const response = await apiClient.get<MemoID[]>(url)

  const ids = response.data
  devDebug(`[getMemoIds] 返回 ${ids.length} 条 ID`)
  // 按ID降序排列
  return ids.sort((a, b) => b - a)
}

// 获取单个笔记
const getMemo = async (id: MemoID): Promise<Memo> => {
  const response = await apiClient.get<MemoDto>(`/memo/${id}`)
  devDebug(`[getMemo] 返回笔记`, response.data)

  const ct_utc = memoUtcArrayToIso(response.data.ct_utc) ?? ''
  const mt_utc = memoUtcArrayToIso(response.data.mt_utc) ?? ''
  if (!ct_utc) console.warn('[getMemo] 无法解析 ct_utc', response.data.ct_utc)
  if (!mt_utc) console.warn('[getMemo] 无法解析 mt_utc', response.data.mt_utc)

  const memo = new Memo(
    response.data.id,
    ct_utc,
    mt_utc,
    response.data.tags,
    response.data.content,
  )
  return memo
}

// 批量获取笔记
const getMemos = async (ids: MemoID[]): Promise<Memo[]> => {
  if (ids.length === 0) {
    return []
  }

  const response = await apiClient.post<MemoDto[]>(`/memo/batch`, ids)
  const fetchedMemos = response.data.map((data) => {
    const ct_utc = memoUtcArrayToIso(data.ct_utc) ?? ''
    const mt_utc = memoUtcArrayToIso(data.mt_utc) ?? ''
    if (!ct_utc) console.warn('[getMemos] 无法解析 ct_utc', data.ct_utc)
    if (!mt_utc) console.warn('[getMemos] 无法解析 mt_utc', data.mt_utc)
    return new Memo(data.id, ct_utc, mt_utc, data.tags, data.content)
  })

  // 按ID降序排列
  return fetchedMemos.sort((a, b) => b.id - a.id)
}

// 创建笔记，返回新建的笔记ID
const createMemo = async (info: MemoCreate): Promise<MemoID> => {
  const response = await apiClient.post<MemoID>(`/memo`, info)
  return response.data
}

// 更新笔记，返回更新的笔记ID
const updateMemo = async (id: MemoID, info: MemoCreate): Promise<MemoID> => {
  const response = await apiClient.put<MemoID>(`/memo/${id}`, info)
  return response.data
}

// 删除笔记，返回删除的笔记ID
const deleteMemo = async (id: MemoID): Promise<MemoID> => {
  const response = await apiClient.delete<MemoID>(`/memo/${id}`)
  return response.data
}

export { getMemoIds, getMemo, getMemos, createMemo, updateMemo, deleteMemo }
