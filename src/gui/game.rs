use crate::{AppState, simulation::SimulationState};

pub fn draw_game_gui(state: &mut AppState) {
    use yakui::{column, text};

    let (pitch, yaw, _) = state.camera.rotation().to_euler(glam::EulerRot::YXZ);
    let pitch = pitch.to_degrees();
    let yaw = yaw.to_degrees();

    let simulation_state = match state.simulation.simulation_state {
        SimulationState::Running => "Running",
        SimulationState::Paused => "Paused",
    };

    column(|| {
        text(20.0, format!("Hello, jolt!!"));
        text(
            10.0,
            format!("Camera position: {}", state.camera.position()),
        );
        text(10.0, format!("Camera pitch: {pitch}",));
        text(10.0, format!("Camera yaw: {yaw}",));
        text(10.0, format!("Simulation state: {simulation_state}",));
    });
}
