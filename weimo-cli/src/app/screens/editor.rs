use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};

use ratatui_vi::{ViEffect, ViMode};

use crate::domain::tag_completion;

use super::super::{App, Confirm, EditorPresentation, SaveOnSuccess};

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    let km = &app.config.keymap.screen.editor;
    if km.exit_editor_normal.matches_any_chord(key) && app.state.editor.vim.mode() == ViMode::Normal
    {
        if app.state.editor.vim.dirty() {
            app.state
                .global
                .overlays
                .push_confirm(Confirm::DiscardEditor);
        } else {
            app.state.editor.presentation = EditorPresentation::Hidden;
            app.state.main.focus = app.state.editor.return_focus;
            if let Some(presentation) = app.state.editor.restore_preview.take() {
                app.state.main.preview.presentation = presentation;
            }
        }
        return Ok(());
    }

    if key.kind == crossterm::event::KeyEventKind::Press
        && key.modifiers.is_empty()
        && matches!(key.code, KeyCode::Up | KeyCode::Down)
    {
        return Ok(());
    }

    if handle_tag_completion_key(app, key) {
        return Ok(());
    }

    app.state.editor.tag_completion.reset();
    let effects = app.state.editor.vim.handle_key(key.into());
    for effect in effects {
        match effect {
            ViEffect::RequestSave { exit_after } => {
                app.state.editor.save_on_success = if exit_after {
                    SaveOnSuccess::Exit
                } else {
                    SaveOnSuccess::Stay
                };
                return app.save_editor();
            }
            ViEffect::RequestExit => {
                app.state.editor.presentation = EditorPresentation::Hidden;
                app.state.main.focus = app.state.editor.return_focus;
                if let Some(presentation) = app.state.editor.restore_preview.take() {
                    app.state.main.preview.presentation = presentation;
                }
            }
            ViEffect::OpenConfirmDiscard => {
                app.state
                    .global
                    .overlays
                    .push_confirm(Confirm::DiscardEditor);
            }
            ViEffect::Status(_) => {}
        }
    }
    Ok(())
}

fn handle_tag_completion_key(app: &mut App, key: KeyEvent) -> bool {
    if app.state.editor.vim.mode() != ViMode::Insert {
        return false;
    }

    let Some(meta) = app.state.main.tag_meta.as_ref() else {
        return false;
    };
    let Some(session) = tag_completion::session_for_cursor(
        meta,
        app.state.editor.vim.buffer().lines(),
        app.state.editor.vim.buffer().cursor_pos_bytes(),
    ) else {
        return false;
    };

    if key.code == KeyCode::Char(' ') && key.modifiers.is_empty() {
        if let Some(accepted) = replace_trailing_tag_slash_with_space(app, &session) {
            apply_tag_completion_text(app, session.row, accepted);
            return true;
        }
        return false;
    }

    match key.code {
        KeyCode::Tab if key.modifiers.is_empty() => {
            app.state
                .editor
                .tag_completion
                .select_next(session.suggestions.len());
            true
        }
        KeyCode::Enter if key.modifiers.is_empty() => {
            accept_tag_completion(app, &session);
            true
        }
        _ => false,
    }
}

fn accept_tag_completion(app: &mut App, session: &tag_completion::TagCompletionSession) {
    let selected = app
        .state
        .editor
        .tag_completion
        .selected(session.suggestions.len());
    let Some(suggestion) = session.suggestions.get(selected) else {
        return;
    };

    let current_text = app.state.editor.vim.buffer().text();
    let lines: Vec<String> = current_text.split('\n').map(ToString::to_string).collect();
    let Some(current_line) = lines.get(session.row).cloned() else {
        return;
    };
    let accepted = tag_completion::accept_suggestion(&current_line, session, suggestion);
    apply_tag_completion_text(app, session.row, accepted);
}

fn replace_trailing_tag_slash_with_space(
    app: &App,
    session: &tag_completion::TagCompletionSession,
) -> Option<tag_completion::AcceptedTagCompletion> {
    let current_text = app.state.editor.vim.buffer().text();
    let lines: Vec<String> = current_text.split('\n').map(ToString::to_string).collect();
    let current_line = lines.get(session.row)?;
    tag_completion::accept_space_after_trailing_slash(current_line, session)
}

fn apply_tag_completion_text(
    app: &mut App,
    row: usize,
    accepted: tag_completion::AcceptedTagCompletion,
) {
    let current_text = app.state.editor.vim.buffer().text();
    let mut lines: Vec<String> = current_text.split('\n').map(ToString::to_string).collect();
    let Some(line) = lines.get_mut(row) else {
        return;
    };
    *line = accepted.line;

    app.state.editor.vim.replace_text(&lines.join("\n"));
    app.state
        .editor
        .vim
        .buffer_mut()
        .set_cursor_bytes(row, accepted.cursor_col_byte);
    app.state.editor.tag_completion.reset();
    app.reset_editor_render_cache();
    app.state.editor.markdown_highlighter.borrow_mut().reset();
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::{AppState, EditorPresentation, Screen};
    use crate::config;
    use crate::model::TreeMeta;

    use super::*;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    fn show_editor(app: &mut App) {
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = EditorPresentation::Overlay;
    }

    fn key(code: KeyCode) -> KeyEvent {
        key_with_modifiers(code, KeyModifiers::empty())
    }

    fn key_with_modifiers(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn sample_tag_meta() -> TreeMeta {
        TreeMeta {
            label: "全部".to_string(),
            tag: String::new(),
            item_count: 4,
            children: vec![
                TreeMeta {
                    label: "docs".to_string(),
                    tag: "docs".to_string(),
                    item_count: 2,
                    children: vec![
                        TreeMeta {
                            label: "search".to_string(),
                            tag: "docs/search".to_string(),
                            item_count: 1,
                            children: vec![],
                        },
                        TreeMeta {
                            label: "series".to_string(),
                            tag: "docs/series".to_string(),
                            item_count: 1,
                            children: vec![TreeMeta {
                                label: "leaf".to_string(),
                                tag: "docs/series/leaf".to_string(),
                                item_count: 1,
                                children: vec![],
                            }],
                        },
                        TreeMeta {
                            label: "setup".to_string(),
                            tag: "docs/setup".to_string(),
                            item_count: 1,
                            children: vec![],
                        },
                    ],
                },
                TreeMeta {
                    label: "design".to_string(),
                    tag: "design".to_string(),
                    item_count: 2,
                    children: vec![],
                },
            ],
        }
    }

    fn enter_insert_end(vim: &mut ratatui_vi::ViEditor) {
        let _ = vim.handle_key(key(KeyCode::Char('A')).into());
        assert_eq!(vim.mode(), ViMode::Insert);
    }

    #[test]
    fn enter_accepts_top_level_tag_completion() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.main.tag_meta = Some(sample_tag_meta());
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("#do");
        enter_insert_end(&mut app.state.editor.vim);

        on_key(&mut app, key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "#docs/");
        assert_eq!(
            app.state.editor.vim.buffer().cursor_pos_bytes(),
            (0, "#docs/".len())
        );
        let next = tag_completion::session_for_cursor(
            app.state.main.tag_meta.as_ref().unwrap(),
            app.state.editor.vim.buffer().lines(),
            app.state.editor.vim.buffer().cursor_pos_bytes(),
        )
        .unwrap();
        assert_eq!(next.parent_tag, "docs");
        assert_eq!(
            next.suggestions
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            vec!["search", "series", "setup"]
        );
    }

    #[test]
    fn space_after_auto_appended_slash_removes_the_slash() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.main.tag_meta = Some(sample_tag_meta());
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("#do");
        enter_insert_end(&mut app.state.editor.vim);

        on_key(&mut app, key(KeyCode::Enter)).unwrap();
        on_key(&mut app, key(KeyCode::Char(' '))).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "#docs ");
        assert_eq!(
            app.state.editor.vim.buffer().cursor_pos_bytes(),
            (0, "#docs ".len())
        );
    }

    #[test]
    fn tab_cycles_then_enter_accepts_next_tag_completion() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.main.tag_meta = Some(sample_tag_meta());
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("#d");
        enter_insert_end(&mut app.state.editor.vim);

        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        on_key(&mut app, key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "#design");
        assert_eq!(
            app.state.editor.vim.buffer().cursor_pos_bytes(),
            (0, "#design".len())
        );
        assert!(
            tag_completion::session_for_cursor(
                app.state.main.tag_meta.as_ref().unwrap(),
                app.state.editor.vim.buffer().lines(),
                app.state.editor.vim.buffer().cursor_pos_bytes(),
            )
            .is_none()
        );
    }

    #[test]
    fn enter_accepts_nested_tag_completion_after_slash() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.main.tag_meta = Some(sample_tag_meta());
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("#docs/se");
        enter_insert_end(&mut app.state.editor.vim);

        on_key(&mut app, key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "#docs/search");
        assert_eq!(
            app.state.editor.vim.buffer().cursor_pos_bytes(),
            (0, "#docs/search".len())
        );
        assert!(
            tag_completion::session_for_cursor(
                app.state.main.tag_meta.as_ref().unwrap(),
                app.state.editor.vim.buffer().lines(),
                app.state.editor.vim.buffer().cursor_pos_bytes(),
            )
            .is_none()
        );
    }

    #[test]
    fn backtab_no_longer_cycles_tag_completion() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.main.tag_meta = Some(sample_tag_meta());
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("#d");
        enter_insert_end(&mut app.state.editor.vim);

        on_key(&mut app, key(KeyCode::BackTab)).unwrap();
        on_key(&mut app, key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "#docs/");
        assert_eq!(
            app.state.editor.vim.buffer().cursor_pos_bytes(),
            (0, "#docs/".len())
        );
    }

    #[test]
    fn up_down_arrows_no_longer_move_editor_cursor() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("a\nb");
        let initial_cursor = app.state.editor.vim.buffer().cursor();

        on_key(&mut app, key(KeyCode::Down)).unwrap();
        on_key(&mut app, key(KeyCode::Up)).unwrap();

        assert_eq!(app.state.editor.vim.buffer().cursor(), initial_cursor);
    }
}
