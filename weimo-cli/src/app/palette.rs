pub use crate::tui::ratatui_command_palette::PaletteState;

#[cfg(test)]
mod tests {
    use url::Url;

    use crate::api::ApiClient;
    use crate::config;

    use super::*;
    use crate::app::{App, AppState, Screen};

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    #[test]
    fn palette_shows_available_commands() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Login;
        let commands = app.palette_commands();
        let p = PaletteState::new(commands);
        assert!(!p.filtered_indices().is_empty());
    }
}
