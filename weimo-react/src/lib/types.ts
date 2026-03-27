export type ThemePreference = "light" | "dark" | "system";
export type Tag = string;
export type MemoId = number;

export interface Token {
  token: string;
  token_type: string;
}

export interface UserCreate {
  username: string;
  password: string;
  nickname?: string;
}

export interface UserLogin {
  username: string;
  password: string;
}

export interface User {
  username: string;
  hashed_password: string;
  nickname: string;
}

export type MemoUtcArray = [
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
];

export interface MemoDto {
  id: MemoId;
  ct_utc: MemoUtcArray;
  mt_utc: MemoUtcArray;
  tags: Tag[];
  content: string;
}

export interface Memo {
  id: MemoId;
  createdAt: string;
  updatedAt: string;
  tags: Tag[];
  content: string;
}

export interface MemoPayload {
  content: string;
  tags: Tag[];
}

export type MemoDateFilter =
  | {
      kind: "day";
      year: number;
      month: number;
      day: number;
    }
  | {
      kind: "month";
      year: number;
      month: number;
    }
  | {
      kind: "year";
      year: number;
    };

export interface MemoTextFilter {
  contains: string;
}

export interface MemoSearchQuery {
  tag?: Tag;
  created_at?: MemoDateFilter;
  text?: MemoTextFilter;
}

export interface MemoSearchRequest extends MemoSearchQuery {
  cursor?: string | null;
  page_size?: number;
}

export interface MemoSearchPageDto {
  items: MemoDto[];
  next_cursor: string | null;
  has_more: boolean;
  total_count: number;
}

export interface MemoSearchPage {
  items: Memo[];
  nextCursor: string | null;
  hasMore: boolean;
  totalCount: number;
}

export interface TagTree {
  label: string;
  tag: Tag;
  item_count: number;
  children: TagTree[];
}

export type DailyNoteCount = Array<[number, number]>;

export interface Stats {
  note_count: number;
  tag_count: number;
  word_count: number;
  daily_note_count: DailyNoteCount;
}
