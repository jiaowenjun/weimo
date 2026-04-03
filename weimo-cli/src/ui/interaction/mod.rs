mod context;
mod dock;
mod keys;
mod model;
mod sections;

pub(crate) use context::{HelpContext, help_context, help_context_label};
pub(crate) use dock::command_dock_summary;
pub(crate) use model::{InteractionItem, InteractionSection};
pub(crate) use sections::shared_interaction_sections;

#[cfg(test)]
mod tests {
    use super::{HelpContext, dock::dock_hints_from_sections, shared_interaction_sections};
    use crate::config::AppConfig;

    #[test]
    fn main_tag_search_keeps_help_focused_but_retains_back_hint_for_dock() {
        let cfg = AppConfig::default();
        let sections = shared_interaction_sections(
            HelpContext::MainTags {
                search_active: true,
            },
            &cfg.keymap,
        )
        .expect("missing main tag search sections");

        assert_eq!(sections.len(), 1);
        assert!(
            sections[0]
                .items
                .iter()
                .any(|item| item.help_desc.is_none())
        );

        let dock = dock_hints_from_sections(&sections);
        assert_eq!(dock.exit.as_deref(), Some("Esc 返回"));
        assert_eq!(dock.navigation.as_deref(), Some("j/k 上下移动"));
    }

    #[test]
    fn applied_memo_search_prioritizes_search_hint_before_list_navigation() {
        let cfg = AppConfig::default();
        let sections = shared_interaction_sections(
            HelpContext::MainMemos {
                sidebar_visible: true,
                search_editing: false,
                search_applied: true,
            },
            &cfg.keymap,
        )
        .expect("missing applied memo search sections");

        let dock = dock_hints_from_sections(&sections);
        assert_eq!(dock.exit.as_deref(), Some("Esc 清除"));
        assert_eq!(dock.navigation.as_deref(), Some("/ 修改  j/k 上下移动"));
    }
}
