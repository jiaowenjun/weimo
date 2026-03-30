use serde::{Deserialize, Serialize};
use std::fmt::Write;
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};

pub type MemoId = u32;

/// 创建笔记所需的信息
#[derive(Debug, Serialize, Deserialize)]
pub struct MemoCreate {
    /// 笔记内容
    pub content: String,
    /// 笔记标签列表
    pub tags: Vec<String>,
}

/// 更新笔记所需的信息
#[derive(Debug, Serialize, Deserialize)]
pub struct MemoUpdate {
    /// 可选的笔记内容，如果不更新则为 None
    pub content: Option<String>,
    /// 可选的笔记标签列表，如果不更新则为 None
    pub tags: Option<Vec<String>>,
}

/// 笔记结构体，表示一条备忘记录
#[derive(Debug, Serialize, Deserialize)]
pub struct Memo {
    /// 唯一标识符
    id: MemoId,
    /// 创建时间: UTC 时间
    ct_utc: OffsetDateTime,
    /// 修改时间: UTC 时间
    mt_utc: OffsetDateTime,
    /// 标签列表
    tags: Vec<String>,
    /// 内容
    content: String,
}

impl Memo {
    /// 创建新笔记
    pub fn create(info: MemoCreate, id: MemoId) -> Self {
        let now = OffsetDateTime::now_utc();
        Self {
            id,
            ct_utc: now,
            mt_utc: now,
            tags: info.tags,
            content: info.content,
        }
    }

    /// 笔记ID
    pub fn id(&self) -> &MemoId {
        &self.id
    }

    /// 获取笔记标签
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// 获取笔记内容
    pub fn content(&self) -> &str {
        &self.content
    }

    /// 笔记字数
    pub fn word_cnt(&self) -> usize {
        self.content.chars().count()
    }

    /// 创建时间: UTC 时间
    pub fn create_t_utc(&self) -> OffsetDateTime {
        self.ct_utc
    }

    /// 创建时间: 本地时间
    pub fn create_t(&self) -> OffsetDateTime {
        // UTC 时间转换为本地时间
        self.ct_utc
            .to_offset(UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC))
    }

    /// 更新内容并更新修改时间
    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_owned();
        self.mt_utc = OffsetDateTime::now_utc();
    }

    /// 更新标签(不更新修改时间)
    pub fn set_tags(&mut self, tags: &[String]) {
        self.tags = tags.to_owned();
    }

    /// 创建 YAML FrontMatter
    fn to_front_matter(&self) -> String {
        let create_time = self.ct_utc.format(&Rfc3339).unwrap();
        let modify_time = self.mt_utc.format(&Rfc3339).unwrap();

        let mut front_matter = String::new();
        writeln!(&mut front_matter, "id: {}", self.id).unwrap();
        writeln!(&mut front_matter, "ct: {create_time}").unwrap();
        writeln!(&mut front_matter, "mt: {modify_time}").unwrap();

        if self.tags.is_empty() {
            writeln!(&mut front_matter, "tags: []").unwrap();
        } else {
            writeln!(&mut front_matter, "tags:").unwrap();
            for tag in &self.tags {
                writeln!(&mut front_matter, "  - {tag}").unwrap();
            }
        }

        front_matter
    }

    /// 保存为 markdown + YAML FrontMatter 格式
    pub fn to_markdown(&self) -> String {
        format!("---\n{}---\n\n{}", self.to_front_matter(), self.content)
    }

    /// 从 markdown + YAML FrontMatter 格式解析笔记
    ///
    /// 该函数用于解析包含 YAML FrontMatter 的 Markdown 文档，并从中提取笔记信息。
    /// 期望的格式为：
    /// ```
    /// ---
    /// id: 123
    /// ct: 2023-01-01T00:00:00Z
    /// mt: 2023-01-01T00:00:00Z
    /// tags:
    ///   - tag1
    ///   - tag2
    /// ---
    ///
    /// 笔记内容...
    /// ```
    ///
    /// # 参数
    /// * `md` - 包含 YAML FrontMatter 的 Markdown 文本
    ///
    /// # 返回值
    /// * `Some(Memo)` - 成功解析时返回笔记对象
    /// * `None` - 解析失败时返回 None（格式错误、缺少必需字段等）
    pub fn parse_markdown(md: &str) -> Option<Self> {
        // 去掉开头和末尾的空行，标准化输入
        let md = md.trim();

        // 规范化行结尾，将 Windows 风格的 CRLF 转换为 LF
        let md = md.replace("\r\n", "\n");

        // 检查是否以 YAML FrontMatter 分隔符 "---\n" 开头
        // 如果不是，说明这不是标准的 FrontMatter 格式文档
        if !md.starts_with("---\n") {
            return None;
        }

        // 在去掉开头 "---\n" 后的内容中查找结束分隔符 "\n---\n"
        // 这标志着 FrontMatter 部分的结束
        let content_start = md[4..].find("\n---\n")?;
        let front_matter_end = content_start + 4; // 相对于整个文档的位置

        // 提取 FrontMatter 部分（不包含开头和结尾的分隔符）
        let front_matter = &md[4..front_matter_end];

        // 计算正文内容的起始位置，需要跳过结束分隔符 "\n---\n"（5个字符）
        let content_start_idx = front_matter_end + 5;

        // 提取正文内容，处理可能存在的额外换行符
        let content = if content_start_idx < md.len() {
            let remaining = &md[content_start_idx..];
            // 如果正文前有额外的换行符，去掉一个
            if let Some(stripped) = remaining.strip_prefix('\n') {
                stripped
            } else {
                remaining
            }
        } else {
            // 如果没有正文内容，返回空字符串
            ""
        };

        // 初始化用于存储解析结果的变量
        let mut id: Option<MemoId> = None; // 笔记ID
        let mut ct_utc: Option<OffsetDateTime> = None; // 创建时间
        let mut mt_utc: Option<OffsetDateTime> = None; // 修改时间
        let mut tags: Vec<String> = Vec::new(); // 标签列表
        let mut in_tags_section = false; // 标记是否正在解析标签列表部分

        // 逐行解析 FrontMatter 内容
        for line in front_matter.lines() {
            let line = line.trim(); // 去除行首尾空白字符

            // 跳过空行
            if line.is_empty() {
                continue;
            }

            // 解析 ID 字段：格式为 "id: 数字"
            if line.starts_with("id:") {
                if let Some(id_str) = line.strip_prefix("id:").map(|s| s.trim()) {
                    // 尝试将 ID 字符串解析为数字
                    id = id_str.parse().ok();
                }
            }
            // 解析创建时间字段：格式为 "ct: RFC3339时间戳"
            else if line.starts_with("ct:") {
                if let Some(ct_str) = line.strip_prefix("ct:").map(|s| s.trim()) {
                    // 使用 RFC3339 格式解析时间戳
                    ct_utc = OffsetDateTime::parse(ct_str, &Rfc3339).ok();
                }
            }
            // 解析修改时间字段：格式为 "mt: RFC3339时间戳"
            else if line.starts_with("mt:") {
                if let Some(mt_str) = line.strip_prefix("mt:").map(|s| s.trim()) {
                    // 使用 RFC3339 格式解析时间戳
                    mt_utc = OffsetDateTime::parse(mt_str, &Rfc3339).ok();
                }
            }
            // 解析标签字段：可能是 "tags: []" 或 "tags:" 后跟列表
            else if line.starts_with("tags:") {
                let tags_value = line.strip_prefix("tags:").map(|s| s.trim()).unwrap_or("");

                if tags_value == "[]" {
                    // 情况1：空标签数组 "tags: []"
                    tags.clear();
                    in_tags_section = false;
                } else if tags_value.is_empty() {
                    // 情况2：开始多行标签列表 "tags:"
                    in_tags_section = true;
                    tags.clear();
                }
                // 注：其他格式（如 "tags: [tag1, tag2]"）暂不支持
            }
            // 解析标签列表项：格式为 "- 标签名"
            else if in_tags_section && line.starts_with("- ") {
                if let Some(tag) = line.strip_prefix("- ") {
                    tags.push(tag.to_string());
                }
            }
            // 处理空标签项：格式为单独的 "-"
            else if in_tags_section && line == "-" {
                // 处理被trim后变成单独"-"的空标签（原本可能是"  - "）
                tags.push(String::new());
            }
            // 遇到其他非标签相关的行，结束标签解析
            else {
                in_tags_section = false;
            }
        }

        // 验证必需的字段是否都已成功解析
        // 如果任何一个必需字段缺失，返回 None
        let id = id?; // ID 是必需的
        let ct_utc = ct_utc?; // 创建时间是必需的
        let mt_utc = mt_utc?; // 修改时间是必需的

        // 所有必需字段都已成功解析，构造并返回 Memo 对象
        Some(Self {
            id,                           // 笔记唯一标识符
            ct_utc,                       // 创建时间（UTC）
            mt_utc,                       // 修改时间（UTC）
            tags,                         // 标签列表（可能为空）
            content: content.to_string(), // 正文内容（转换为 String）
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;
    use time::format_description::well_known::Rfc3339;

    /// 测试字数计算功能
    #[test]
    fn test_word_cnt() {
        let memo = Memo {
            id: 123,
            ct_utc: OffsetDateTime::now_utc(),
            mt_utc: OffsetDateTime::now_utc(),
            tags: vec!["测试".to_string()],
            content: "这是一个测试内容".to_string(),
        };
        assert_eq!(memo.word_cnt(), 8);
    }

    /// 测试创建时间
    #[test]
    fn test_create_t() {
        let memo = Memo {
            id: 123,
            ct_utc: OffsetDateTime::parse("2021-01-01T00:00:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::now_utc(),
            tags: vec![],
            content: String::new(),
        };
        let dt = memo.create_t();
        assert_eq!(dt.year(), 2021);
        assert_eq!(dt.month() as u8, 1);
        assert_eq!(dt.day(), 1);
    }

    /// 测试修改时间
    #[test]
    fn test_modify_t() {
        let memo = Memo {
            id: 123,
            ct_utc: OffsetDateTime::parse("2021-01-01T00:00:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::parse("2021-01-02T00:00:00Z", &Rfc3339).unwrap(),
            tags: vec![],
            content: String::new(),
        };
        let dt = memo.mt_utc;
        assert_eq!(dt.year(), 2021);
        assert_eq!(dt.month() as u8, 1);
        assert_eq!(dt.day(), 2);
    }

    /// 测试创建笔记
    #[test]
    fn test_from_add_info() {
        let info = MemoCreate {
            content: "测试内容".to_string(),
            tags: vec!["标签1".to_string(), "标签2".to_string()],
        };

        let memo = Memo::create(info, 123);

        assert_eq!(memo.content, "测试内容");
        assert_eq!(memo.tags, vec!["标签1", "标签2"]);
        assert_eq!(memo.ct_utc, memo.mt_utc); // 创建时间和更新时间应该相同
    }

    /// 测试更新内容
    #[test]
    fn test_set_content() {
        let info = MemoCreate {
            content: "原始内容".to_string(),
            tags: vec!["标签".to_string()],
        };

        let mut memo = Memo::create(info, 123);
        let original_ut = memo.mt_utc;

        // 等待一小段时间以确保时间戳变化
        thread::sleep(Duration::from_millis(10));

        memo.set_content("新内容");

        assert_eq!(memo.content, "新内容");
        assert!(memo.mt_utc > original_ut); // 确保更新时间已更新
    }

    /// 测试更新标签
    #[test]
    fn test_set_tags() {
        let info = MemoCreate {
            content: "测试内容".to_string(),
            tags: vec!["原始标签".to_string()],
        };

        let mut memo = Memo::create(info, 123);
        let original_ut = memo.mt_utc;

        thread::sleep(Duration::from_millis(10));

        memo.set_tags(&[
            "标签1".to_string(),
            "标签2".to_string(),
            "标签3".to_string(),
        ]);

        assert_eq!(memo.tags, vec!["标签1", "标签2", "标签3"]);
        assert_eq!(memo.mt_utc, original_ut); // 确保不更新修改时间
    }

    /// 测试综合更新内容和标签
    #[test]
    fn test_update_memo() {
        let info = MemoCreate {
            content: "原始内容".to_string(),
            tags: vec!["原始标签".to_string()],
        };

        let mut memo = Memo::create(info, 123);
        let original_ct = memo.ct_utc;
        let original_id = memo.id;

        thread::sleep(Duration::from_millis(10));

        memo.set_content("更新内容");
        memo.set_tags(&["新标签1".to_string(), "新标签2".to_string()]);

        // 验证内容和标签已更新
        assert_eq!(memo.content, "更新内容");
        assert_eq!(memo.tags, vec!["新标签1", "新标签2"]);

        // 验证 ID 和创建时间保持不变
        assert_eq!(memo.id, original_id);
        assert_eq!(memo.ct_utc, original_ct);

        // 验证更新时间已变更
        assert!(memo.mt_utc > original_ct);
    }

    /// 测试序列化和反序列化
    #[test]
    fn test_memo_serialization() {
        let memo = Memo {
            id: 123,
            ct_utc: OffsetDateTime::parse("2021-01-01T00:00:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::parse("2021-01-01T00:00:00Z", &Rfc3339).unwrap(),
            tags: vec!["标签1".to_string(), "标签2".to_string()],
            content: "测试内容".to_string(),
        };

        // 序列化为 JSON
        let json = serde_json::to_string(&memo).unwrap();
        println!("序列化结果: {}", json);

        // 反序列化回 Memo
        let deserialized_memo: Memo = serde_json::from_str(&json).unwrap();

        // 验证反序列化后的数据是否与原始数据一致
        assert_eq!(memo.id, deserialized_memo.id);
        assert_eq!(memo.content, deserialized_memo.content);
        assert_eq!(memo.tags, deserialized_memo.tags);

        // 验证时间戳
        assert_eq!(
            memo.ct_utc.unix_timestamp(),
            deserialized_memo.ct_utc.unix_timestamp()
        );
        assert_eq!(
            memo.mt_utc.unix_timestamp(),
            deserialized_memo.mt_utc.unix_timestamp()
        );
    }

    /// 测试创建结构体的序列化和反序列化
    #[test]
    fn test_add_memo_info_serialization() {
        let add_info = MemoCreate {
            content: "测试内容".to_string(),
            tags: vec!["标签1".to_string(), "标签2".to_string()],
        };

        // 序列化为 JSON
        let json = serde_json::to_string(&add_info).unwrap();
        println!("AddMemoInfo 序列化结果: {}", json);

        // 反序列化回 AddMemoInfo
        let deserialized_info: MemoCreate = serde_json::from_str(&json).unwrap();

        // 验证反序列化后的数据是否与原始数据一致
        assert_eq!(add_info.content, deserialized_info.content);
        assert_eq!(add_info.tags, deserialized_info.tags);
    }

    /// 测试更新结构体的序列化和反序列化
    #[test]
    fn test_upd_memo_info_serialization() {
        let upd_info = MemoUpdate {
            content: Some("更新的内容".to_string()),
            tags: Some(vec!["新标签1".to_string(), "新标签2".to_string()]),
        };

        // 序列化为 JSON
        let json = serde_json::to_string(&upd_info).unwrap();
        println!("UpdMemoInfo 序列化结果: {}", json);

        // 反序列化回 UpdMemoInfo
        let deserialized_info: MemoUpdate = serde_json::from_str(&json).unwrap();

        // 验证反序列化后的数据是否与原始数据一致
        assert_eq!(upd_info.content, deserialized_info.content);
        assert_eq!(upd_info.tags, deserialized_info.tags);

        // 测试部分更新
        let partial_upd_info = MemoUpdate {
            content: Some("只更新内容".to_string()),
            tags: None,
        };

        let json = serde_json::to_string(&partial_upd_info).unwrap();
        println!("部分更新 UpdMemoInfo 序列化结果: {}", json);

        let deserialized_partial: MemoUpdate = serde_json::from_str(&json).unwrap();
        assert_eq!(partial_upd_info.content, deserialized_partial.content);
        assert_eq!(partial_upd_info.tags, deserialized_partial.tags);
    }

    /// 测试 YAML FrontMatter 生成（包含标签）
    #[test]
    fn test_to_markdown_with_tags() {
        let memo = Memo {
            id: 42,
            ct_utc: OffsetDateTime::parse("2021-01-01T00:00:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::parse("2021-01-02T12:34:56Z", &Rfc3339).unwrap(),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
            content: "内容正文".to_string(),
        };

        let expected = "---\nid: 42\nct: 2021-01-01T00:00:00Z\nmt: 2021-01-02T12:34:56Z\ntags:\n  - tag1\n  - tag2\n---\n\n内容正文";
        assert_eq!(memo.to_markdown(), expected);
    }

    /// 测试 YAML FrontMatter 生成（无标签）
    #[test]
    fn test_to_markdown_without_tags() {
        let memo = Memo {
            id: 7,
            ct_utc: OffsetDateTime::parse("2022-05-01T08:00:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::parse("2022-05-01T08:00:00Z", &Rfc3339).unwrap(),
            tags: vec![],
            content: "无标签内容".to_string(),
        };

        let expected = "---\nid: 7\nct: 2022-05-01T08:00:00Z\nmt: 2022-05-01T08:00:00Z\ntags: []\n---\n\n无标签内容";
        assert_eq!(memo.to_markdown(), expected);
    }

    /// 测试从 markdown 解析（包含标签）
    #[test]
    fn test_parse_markdown_with_tags() {
        let markdown = "---\nid: 42\nct: 2021-01-01T00:00:00Z\nmt: 2021-01-02T12:34:56Z\ntags:\n  - tag1\n  - tag2\n---\n\n内容正文";

        let memo = Memo::parse_markdown(markdown).unwrap();

        assert_eq!(memo.id, 42);
        assert_eq!(
            memo.ct_utc,
            OffsetDateTime::parse("2021-01-01T00:00:00Z", &Rfc3339).unwrap()
        );
        assert_eq!(
            memo.mt_utc,
            OffsetDateTime::parse("2021-01-02T12:34:56Z", &Rfc3339).unwrap()
        );
        assert_eq!(memo.tags, vec!["tag1", "tag2"]);
        assert_eq!(memo.content, "内容正文");
    }

    /// 测试从 markdown 解析（无标签）
    #[test]
    fn test_parse_markdown_without_tags() {
        let markdown = "---\nid: 7\nct: 2022-05-01T08:00:00Z\nmt: 2022-05-01T08:00:00Z\ntags: []\n---\n\n无标签内容";

        let memo = Memo::parse_markdown(markdown).unwrap();

        assert_eq!(memo.id, 7);
        assert_eq!(
            memo.ct_utc,
            OffsetDateTime::parse("2022-05-01T08:00:00Z", &Rfc3339).unwrap()
        );
        assert_eq!(
            memo.mt_utc,
            OffsetDateTime::parse("2022-05-01T08:00:00Z", &Rfc3339).unwrap()
        );
        assert_eq!(memo.tags, Vec::<String>::new());
        assert_eq!(memo.content, "无标签内容");
    }

    /// 测试 markdown 往返转换（有标签）
    #[test]
    fn test_markdown_roundtrip_with_tags() {
        let original = Memo {
            id: 123,
            ct_utc: OffsetDateTime::parse("2023-01-01T12:00:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::parse("2023-01-01T13:00:00Z", &Rfc3339).unwrap(),
            tags: vec!["测试".to_string(), "标签".to_string()],
            content: "这是测试内容\n包含多行".to_string(),
        };

        let markdown = original.to_markdown();
        let parsed = Memo::parse_markdown(&markdown).unwrap();

        assert_eq!(original.id, parsed.id);
        assert_eq!(original.ct_utc, parsed.ct_utc);
        assert_eq!(original.mt_utc, parsed.mt_utc);
        assert_eq!(original.tags, parsed.tags);
        assert_eq!(original.content, parsed.content);
    }

    /// 测试 markdown 往返转换（无标签）
    #[test]
    fn test_markdown_roundtrip_without_tags() {
        let original = Memo {
            id: 456,
            ct_utc: OffsetDateTime::parse("2023-02-01T10:30:00Z", &Rfc3339).unwrap(),
            mt_utc: OffsetDateTime::parse("2023-02-01T10:30:00Z", &Rfc3339).unwrap(),
            tags: vec![],
            content: "单行内容".to_string(),
        };

        let markdown = original.to_markdown();
        let parsed = Memo::parse_markdown(&markdown).unwrap();

        assert_eq!(original.id, parsed.id);
        assert_eq!(original.ct_utc, parsed.ct_utc);
        assert_eq!(original.mt_utc, parsed.mt_utc);
        assert_eq!(original.tags, parsed.tags);
        assert_eq!(original.content, parsed.content);
    }

    /// 测试解析无效的 markdown
    #[test]
    fn test_parse_invalid_markdown() {
        // 没有 front matter
        assert!(Memo::parse_markdown("只是普通的内容").is_none());

        // 不完整的 front matter
        assert!(Memo::parse_markdown("---\nid: 123\n").is_none());

        // 缺少必需字段
        assert!(Memo::parse_markdown("---\nid: 123\n---\n内容").is_none());

        // 无效的日期格式
        let invalid_date =
            "---\nid: 123\nct: invalid-date\nmt: 2023-01-01T00:00:00Z\ntags: []\n---\n内容";
        assert!(Memo::parse_markdown(invalid_date).is_none());
    }
}
