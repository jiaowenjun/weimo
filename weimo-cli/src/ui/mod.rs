use ratatui::{
    layout::{Constraint, Direction, Layout},
    prelude::Frame,
};

use crate::app::{App, Screen};

use self::command_dock::{
    command_dock_collapsed_text, command_dock_expanded_hint, command_dock_height,
};
pub(crate) use self::layout::{UiMeasurements, measure_main_layout};
use self::workspace::draw_workspace;

pub(crate) mod adapter;
mod command_dock;
mod components;
pub(crate) mod controller;
pub(crate) mod interaction;
mod layout;
pub(crate) mod state;
mod vm;
mod workspace;

pub fn draw(f: &mut Frame<'_>, app: &mut App) -> UiMeasurements {
    let overlay_active = app.state.global.overlays.is_active();
    let size = f.area();
    let dock_height = command_dock_height(size.width, app);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(dock_height)])
        .split(size);
    let content_area = chunks[0];
    let dock_area = chunks[1];
    let mut measurements = UiMeasurements::default();

    match app.state.global.screen {
        Screen::Login => components::login::draw(
            f,
            vm::LoginVm::new(&app.state),
            overlay_active,
            content_area,
            &app.config.ui,
        ),
        Screen::Register => components::register::draw(
            f,
            vm::RegisterVm::new(&app.state),
            overlay_active,
            content_area,
            &app.config.ui,
        ),
        Screen::Workspace => {
            measurements.main = Some(measure_main_layout(content_area, &app.config.ui));
            draw_workspace(f, app, content_area, &mut measurements);
        }
    }

    let (dock_left, dock_right) = command_dock_collapsed_text(app);
    components::command_dock::draw_collapsed(f, dock_area, &dock_left, &dock_right);
    if app.command_dock_expanded() {
        components::command_dock::draw_expanded(
            f,
            dock_area,
            &app.state.global.command_dock.palette,
            &command_dock_expanded_hint(app),
        );
    }

    let top_is_tag_picker = matches!(
        app.state.global.overlays.top(),
        Some(crate::app::Overlay::TagPicker(_))
    );
    for overlay in app.state.global.overlays.iter() {
        match overlay {
            crate::app::Overlay::Help(h) => {
                let max_scroll = components::overlay::draw_help(
                    f,
                    vm::HelpVm::new(app),
                    h.scroll,
                    &app.config.keymap,
                    &app.config.ui,
                );
                measurements.help_max_scroll = Some(max_scroll);
            }
            crate::app::Overlay::TagPicker(_) => {
                components::overlay::draw_tag_picker(
                    f,
                    &mut app.ui.main.tag_state,
                    &app.config.ui,
                    top_is_tag_picker,
                );
            }
            crate::app::Overlay::Confirm(confirm) => {
                components::overlay::draw_confirm(
                    f,
                    vm::ConfirmVm::new(*confirm),
                    &app.config.keymap,
                    &app.config.ui,
                );
            }
        }
    }
    measurements
}
