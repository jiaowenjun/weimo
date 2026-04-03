use regex::Regex;

use crate::tui::ratatui_vi::command::{CmdlineAction, CmdlineKind};
use crate::tui::ratatui_vi::search::{SearchState, search};
use crate::tui::ratatui_vi::substitute::{
    SubstituteRange, parse_substitute_command, transform_substitute_replace,
};

use super::{ViEditor, ViEffect, ViMode};

impl ViEditor {
    pub(super) fn execute_cmdline(&mut self, action: CmdlineAction) -> Vec<ViEffect> {
        match action {
            CmdlineAction::Cancel => {
                self.session.mode = ViMode::Normal;
                self.session.cmdline.clear();
                Vec::new()
            }
            CmdlineAction::Backspace => {
                self.session.cmdline.pop();
                Vec::new()
            }
            CmdlineAction::Push(c) => {
                self.session.cmdline.push(c);
                Vec::new()
            }
            CmdlineAction::Execute => {
                let raw = self.session.cmdline.trim().to_string();
                self.session.cmdline.clear();
                self.session.mode = ViMode::Normal;
                match &self.session.cmdline_kind {
                    CmdlineKind::Ex => {
                        if let Some(result) = self.try_execute_substitute(&raw) {
                            return result;
                        }
                        match raw.as_str() {
                            "q" => {
                                if self.session.dirty {
                                    vec![ViEffect::OpenConfirmDiscard]
                                } else {
                                    vec![ViEffect::RequestExit]
                                }
                            }
                            "w" => vec![ViEffect::RequestSave { exit_after: false }],
                            "wq" => vec![ViEffect::RequestSave { exit_after: true }],
                            _ => vec![ViEffect::Status(format!("未知命令 :{}", raw))],
                        }
                    }
                    CmdlineKind::Search(dir) => {
                        let pattern = raw;
                        let dir = *dir;
                        let ok = search(&mut self.buffer, &pattern, dir, 1);
                        if ok {
                            self.session.last_search = Some(SearchState::new(dir, pattern));
                            self.session.search_highlight = true;
                            Vec::new()
                        } else {
                            vec![ViEffect::Status("未找到匹配".to_string())]
                        }
                    }
                }
            }
        }
    }

    fn try_execute_substitute(&mut self, raw: &str) -> Option<Vec<ViEffect>> {
        let spec = match parse_substitute_command(raw)? {
            Ok(spec) => spec,
            Err(err) => return Some(vec![ViEffect::Status(err)]),
        };
        let pattern = if spec.pattern.is_empty() {
            match &self.session.last_search {
                Some(state) => state.pattern.clone(),
                None => {
                    return Some(vec![ViEffect::Status(
                        "替换命令错误: 未找到上次搜索".to_string(),
                    )]);
                }
            }
        } else {
            spec.pattern
        };
        let replace = transform_substitute_replace(&spec.replace);
        let result = self.apply_substitute(spec.range, &pattern, &replace, spec.global);
        Some(match result {
            Ok(count) if count > 0 => vec![ViEffect::Status(format!("替换 {} 处", count))],
            Ok(_) => vec![ViEffect::Status("未找到匹配".to_string())],
            Err(err) => vec![ViEffect::Status(err)],
        })
    }

    fn apply_substitute(
        &mut self,
        range: SubstituteRange,
        pattern: &str,
        replace: &str,
        global: bool,
    ) -> Result<usize, String> {
        let re = Regex::new(pattern).map_err(|err| format!("替换命令错误: {}", err))?;
        let (saved_row, saved_col) = self.buffer.cursor();
        let line_count = self.buffer.lines.len();
        let (start, end) = match range {
            SubstituteRange::CurrentLine => {
                let row = saved_row.min(line_count.saturating_sub(1));
                (row, row)
            }
            SubstituteRange::WholeFile => {
                if line_count == 0 {
                    return Ok(0);
                }
                (0, line_count.saturating_sub(1))
            }
        };
        let mut total = 0;
        let mut changed = false;
        let mut snapshot = None;
        for row in start..=end {
            let original = self.buffer.lines[row].as_str();
            let (count, replaced) = if global {
                let mut out = String::with_capacity(original.len());
                let mut last_end = 0usize;
                let mut count = 0usize;
                for caps in re.captures_iter(original) {
                    let m = caps.get(0).unwrap();
                    out.push_str(&original[last_end..m.start()]);
                    caps.expand(replace, &mut out);
                    last_end = m.end();
                    count += 1;
                }
                if count == 0 {
                    (0, None)
                } else {
                    out.push_str(&original[last_end..]);
                    (count, Some(out))
                }
            } else {
                let Some(caps) = re.captures(original) else {
                    continue;
                };
                let m = caps.get(0).unwrap();
                let mut out = String::with_capacity(original.len());
                out.push_str(&original[..m.start()]);
                caps.expand(replace, &mut out);
                out.push_str(&original[m.end()..]);
                (1usize, Some(out))
            };

            total += count;
            if let Some(replaced) = replaced
                && replaced != self.buffer.lines[row]
            {
                if snapshot.is_none() {
                    snapshot = Some(self.buffer.clone());
                }
                self.buffer.lines[row] = replaced;
                changed = true;
            }
        }
        if changed {
            self.commit_snapshot(snapshot.unwrap());
        }
        self.buffer.set_cursor(saved_row, saved_col);
        Ok(total)
    }
}
