mod camera;
mod config;
mod frame_timer;
mod graphics;
mod gui;
mod input;
mod simulation;

use crate::{
    camera::Camera,
    config::{CONFIG, Config},
    frame_timer::{DT, FrameTimer},
    graphics::{RenderState, RenderStateFamily, debug_line_renderer::DebugLine},
    gui::{
        debug::{DebugGUIState, draw_debug_gui},
        game::draw_game_gui,
    },
    input::{Input, Keys},
    simulation::Simulation,
};
use arcshift::ArcShift;
use std::{cell::RefCell, rc::Rc, sync::Arc};
use winit::{dpi::LogicalSize, window::WindowAttributes};
use yakui::Yakui;
use yakui_vulkan::YakuiVulkan;
use yakui_winit::YakuiWinit;

pub const GRID_SIZE: u32 = 512;
pub const CELL_SIZE: f32 = 0.5;

pub struct AppState {
    pub window: Arc<winit::window::Window>,
    pub lazy_vulkan: lazy_vulkan::LazyVulkan<RenderStateFamily>,
    pub camera: Camera,
    pub input: Input,
    pub frame_timer: FrameTimer,
    pub simulation: Simulation,
    pub yak: Yakui,
    pub yakui_vulkan: Rc<RefCell<YakuiVulkan>>,
    pub yakui_winit: YakuiWinit,
    pub config: ArcShift<Config>,
    pub debug_gui_state: DebugGUIState,
    debug_lines: Vec<DebugLine>,
}

impl AppState {
    fn handle_input(&mut self) {
        if self.input.just_released(Keys::F8) {
            self.debug_gui_state.toggle();
        }
    }
}

#[derive(Default)]
struct App {
    state: Option<AppState>,
}

impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = event_loop
            .create_window(
                WindowAttributes::default()
                    .with_title("Hello RTS")
                    .with_inner_size(LogicalSize::new(1280, 1024)),
            )
            .unwrap();

        let camera = Camera::new(&window);

        let mut yak = yakui::Yakui::new();
        let (lazy_vulkan, yakui_vulkan) = graphics::init(&window, &mut yak);
        let simulation = Simulation::default();

        let yakui_winit = YakuiWinit::new(&window);

        self.state = Some(AppState {
            window: Arc::new(window),
            simulation,
            lazy_vulkan,
            camera,
            input: Default::default(),
            frame_timer: FrameTimer::new(),
            yak,
            yakui_vulkan: Rc::new(RefCell::new(yakui_vulkan)),
            config: CONFIG.clone(),
            yakui_winit,
            debug_gui_state: DebugGUIState::Hidden,
            debug_lines: Vec::new(),
        })
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        use winit::event::WindowEvent;

        let Some(state) = self.state.as_mut() else {
            return;
        };

        // The logic here is a little weird.
        // First, resized events are special: both we and yakui need to handle them
        if let WindowEvent::Resized(new_size) = event {
            println!("RESIZED: {new_size:?}");
            state
                .yakui_winit
                .handle_window_event(&mut state.yak, &event);

            state.lazy_vulkan.resize(new_size);
            return;
        };

        // Otherwise, yakui can decide it wants to eat the event. We let it.
        if state
            .yakui_winit
            .handle_window_event(&mut state.yak, &event)
        {
            // Om nom nom nom nom
            return;
        }

        // Alright, nobody else wants this event so we may as well use it
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                state.frame_timer.start_frame();

                while state.frame_timer.start_update() {
                    state.debug_lines.clear();
                    // Handle any input required for state management
                    state.handle_input();

                    // Update the camera
                    state.camera.update(&state.input, DT, &state.simulation);

                    // Update the simulation
                    state.simulation.update(
                        &state.input,
                        &state.camera,
                        &mut state.debug_lines,
                        DT,
                    );

                    // Reset the input state
                    state.input.reset_input_state();
                }

                // GUI
                state.yak.start();
                draw_game_gui(state);
                draw_debug_gui(state);
                state.yak.finish();
                state.yak.paint();

                // Draw!
                state.lazy_vulkan.draw(&RenderState {
                    camera: &state.camera,
                    simulation: &state.simulation,
                    yak: &state.yak,
                    yakui_vulkan: state.yakui_vulkan.clone(),
                    debug_lines: &state.debug_lines,
                });

                state.yakui_vulkan.borrow_mut().transfers_submitted();
                state.window.request_redraw();
            }
            // Kick it to the input system
            other => state.input.handle_window_event(other),
        }
    }

    fn device_event(
        &mut self,
        _: &winit::event_loop::ActiveEventLoop,
        _: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        state.input.handle_device_event(event);
    }
}

fn main() {
    use winit::platform::x11::EventLoopBuilderExtX11;
    let event_loop = winit::event_loop::EventLoop::builder()
        .with_x11()
        .build()
        .unwrap();
    graphics::watch_shaders();
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
    event_loop.run_app(&mut App::default()).unwrap();
}
