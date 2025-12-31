use yakui::{MainAxisAlignment, row, slider, text, widgets::List};

use crate::AppState;

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq)]
pub enum DebugGUIState {
    #[default]
    Hidden,
    Visible,
}

impl DebugGUIState {
    pub fn is_visible(&self) -> bool {
        match self {
            DebugGUIState::Visible => true,
            _ => false,
        }
    }

    pub fn toggle(&mut self) {
        *self = match self {
            DebugGUIState::Hidden => DebugGUIState::Visible,
            DebugGUIState::Visible => DebugGUIState::Hidden,
        };

        println!("toggled UI, now {:?}", self);
    }
}

pub fn draw_debug_gui(state: &mut AppState) {
    if state.debug_gui_state != DebugGUIState::Visible {
        return;
    }

    let column = List::column().main_axis_alignment(MainAxisAlignment::End);
    let mut config = state.config.get().clone();

    column.show(|| {
        text(20., "SECRET DEBUG OPTIONS!!!");

        debug_control(&mut config.camera_zoom, "Camera Zoom Speed", 0.1, 4.0);
        debug_control(&mut config.camera_move_speed, "Camera Move Speed", 1., 50.0);
        debug_control(&mut config.camera_look_speed, "Camera Look Speed", 1., 50.0);
    });

    if config == *state.config.get() {
        return;
    }

    std::fs::write(
        "config.json",
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    state.config.update(config);
}

fn debug_control(value: &mut f32, label: &str, min: f64, max: f64) {
    text(16., label.to_string());
    row(|| {
        text(14., format!("Current: {:.2}", *value));
        if let Some(new_value) = slider(*value as f64, min, max).value {
            *value = new_value as f32;
        }
    });
}
