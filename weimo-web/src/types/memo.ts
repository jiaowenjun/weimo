import type { Tag } from './tag'

export type MemoID = number

export type MemoUtcArray = [number, number, number, number, number, number, number, number, number]

export interface MemoDto {
  id: MemoID
  ct_utc: MemoUtcArray
  mt_utc: MemoUtcArray
  tags: Tag[]
  content: string
}

/**
 * 笔记类型接口
 */
export interface MemoInterface {
  id: MemoID // 笔记ID
  ct_utc: string
  mt_utc: string // 更新时间戳
  tags: Tag[] // 标签列表
  content: string // 内容
}

/**
 * 创建笔记所需的信息
 */
export interface MemoCreate {
  content: string
  tags: Tag[]
}

/**
 * 笔记类
 */
export class Memo implements MemoInterface {
  id: MemoID
  ct_utc: string
  mt_utc: string
  tags: Tag[]
  content: string

  /**
   * 构造函数
   */
  constructor(id: MemoID, ct_utc: string, mt_utc: string, tags: Tag[], content: string) {
    this.id = id
    this.ct_utc = ct_utc
    this.mt_utc = mt_utc
    this.tags = tags
    this.content = content
  }

  /**
   * 将标签以 `#tag` 形式附加在内容后面
   */
  content_with_tags(): string {
    const tagsString = this.tags.map((tag) => `#${tag}`).join(' ')
    return `${this.content.trim()}\n\n${tagsString}`
  }

  /**
   * 解析用户输入的内容并提取标签。若无标签，则添加默认标签 “无”。
   */
  static parseContentWithTags(content: string): MemoCreate {
    // 提取标签
    const lines = content.trim().split('\n')
    const lastLine = lines[lines.length - 1] ?? ''
    const tagRegex = /#(\S+)/g // 匹配 #后跟随的任何非空格字符作为标签
    let match: RegExpExecArray | null
    const tags: Tag[] = []
    while ((match = tagRegex.exec(lastLine)) !== null) {
      const tag = match[1]
      if (tag) tags.push(tag)
    }

    if (tags.length > 0) {
      // 如果提取到了标签，则从内容中移除最后一行（标签行）
      lines.pop()
      content = lines.join('\n')
    } else {
      tags.push('无')
    }

    return {
      content,
      tags,
    }
  }
}
