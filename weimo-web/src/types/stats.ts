// 用户每日笔记数量，数组中每个元素为 [日期, 笔记数量]
export type DailyNoteCount = Array<[number, number]>

// 用户统计信息接口
export interface Stats {
  note_count: number
  tag_count: number
  word_count: number
  daily_note_count: DailyNoteCount
}
