use std::collections::HashMap;

use glam::Vec2;
use winit::{
    self,
    event::{DeviceEvent, ElementState, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Keys {
    W,
    S,
    A,
    D,
    C,
    Space,
    Shift,
    Ctrl,
    Esc,
    F8,
    P,
}

impl Keys {
    pub fn from_code(key_code: PhysicalKey) -> Option<Self> {
        Some(match key_code {
            PhysicalKey::Code(KeyCode::KeyW) => Keys::W,
            PhysicalKey::Code(KeyCode::KeyS) => Keys::S,
            PhysicalKey::Code(KeyCode::KeyA) => Keys::A,
            PhysicalKey::Code(KeyCode::KeyD) => Keys::D,
            PhysicalKey::Code(KeyCode::KeyC) => Keys::C,
            PhysicalKey::Code(KeyCode::KeyP) => Keys::P,
            PhysicalKey::Code(KeyCode::ShiftLeft) | PhysicalKey::Code(KeyCode::ShiftRight) => {
                Keys::Shift
            }
            PhysicalKey::Code(KeyCode::ControlLeft) | PhysicalKey::Code(KeyCode::ControlRight) => {
                Keys::Ctrl
            }
            PhysicalKey::Code(KeyCode::Space) => Keys::Space,
            PhysicalKey::Code(KeyCode::Escape) => Keys::Esc,
            PhysicalKey::Code(KeyCode::F8) => Keys::F8,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct MouseState {
    pub position: Option<Vec2>,
    pub left_click_state: PressState,
    pub right_click_state: PressState,
    pub middle_click_state: PressState,
    pub motion: (f64, f64),
}

impl MouseState {
    pub fn left_clicked(&self) -> bool {
        self.left_click_state.just_released()
    }

    #[allow(unused)]
    pub fn right_clicked(&self) -> bool {
        self.right_click_state.just_released()
    }

    #[allow(unused)]
    pub fn middle_clicked(&self) -> bool {
        self.middle_click_state.just_released()
    }

    pub fn left_down(&self) -> bool {
        self.left_click_state.down()
    }

    #[allow(unused)]
    pub fn right_down(&self) -> bool {
        self.right_click_state.down()
    }

    #[allow(unused)]
    pub fn middle_down(&self) -> bool {
        self.middle_click_state.down()
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Copy)]
pub enum PressState {
    #[default]
    Released,
    Down,
    JustReleased,
}

impl PressState {
    #[allow(unused)]
    pub fn down(&self) -> bool {
        match self {
            Self::Down => true,
            _ => false,
        }
    }

    pub fn just_released(&self) -> bool {
        match self {
            Self::JustReleased => true,
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Input {
    pub keyboard_state: HashMap<Keys, PressState>,
    pub mouse_state: MouseState,
    pub camera_zoom: f32,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            mouse_state: Default::default(),
            keyboard_state: Default::default(),
            camera_zoom: 0.,
        }
    }
}

impl Input {
    pub fn is_pressed(&self, key: Keys) -> bool {
        let Some(state) = self.keyboard_state.get(&key) else {
            return false;
        };

        match state {
            PressState::Down | PressState::JustReleased => true,
            _ => false,
        }
    }

    pub fn just_released(&self, key: Keys) -> bool {
        let Some(state) = self.keyboard_state.get(&key) else {
            return false;
        };

        match state {
            PressState::JustReleased => true,
            _ => false,
        }
    }

    pub fn handle_window_event(&mut self, event: winit::event::WindowEvent) {
        match event {
            WindowEvent::MouseInput { state, button, .. } => {
                self.handle_mouse_click(state, button);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.handle_mousewheel(delta);
            }
            WindowEvent::CursorLeft { .. } => {
                self.mouse_state.position = None;
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse_state.position = Some([position.x as f32, position.y as f32].into())
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.handle_keypress(event.state, event.physical_key);
            }
            _ => {}
        }
    }

    pub fn reset_input_state(&mut self) {
        // Reset mouse input
        let mouse_state = &mut self.mouse_state;
        match mouse_state.left_click_state {
            PressState::JustReleased => mouse_state.left_click_state = PressState::Released,
            _ => {}
        };
        match mouse_state.right_click_state {
            PressState::JustReleased => mouse_state.right_click_state = PressState::Released,
            _ => {}
        };
        match mouse_state.middle_click_state {
            PressState::JustReleased => mouse_state.middle_click_state = PressState::Released,
            _ => {}
        };

        // Reset keyboard input
        for (key, state) in self.keyboard_state.iter_mut() {
            match state {
                PressState::JustReleased => {
                    if *key == Keys::F8 {
                        println!("F8 is now Released!");
                    }
                    *state = PressState::Released;
                }
                _ => {}
            }
        }

        // Reset camera zoom?
        self.camera_zoom = 0.;
    }

    fn handle_mousewheel(&mut self, delta: winit::event::MouseScrollDelta) {
        let scroll_amount = match delta {
            winit::event::MouseScrollDelta::LineDelta(_, scroll_y) => -scroll_y,
            winit::event::MouseScrollDelta::PixelDelta(position) => position.y.clamp(-1., 1.) as _,
        };

        self.camera_zoom += scroll_amount;
    }

    pub fn handle_keypress(&mut self, state: ElementState, physical_key: PhysicalKey) -> () {
        if let Some(key) = Keys::from_code(physical_key) {
            self.handle_key(state, key);
        }
    }

    fn handle_mouse_click(&mut self, state: ElementState, button: winit::event::MouseButton) {
        let mouse_input_state = &mut self.mouse_state;
        let left = &mut mouse_input_state.left_click_state;
        let right = &mut mouse_input_state.right_click_state;
        let middle = &mut mouse_input_state.middle_click_state;

        log::debug!("Mouse presssed: {button:?}");

        match (state, button) {
            (ElementState::Pressed, winit::event::MouseButton::Left) => {
                *left = PressState::Down;
            }
            (ElementState::Pressed, winit::event::MouseButton::Right) => {
                *right = PressState::Down;
            }
            (ElementState::Pressed, winit::event::MouseButton::Middle) => {
                *middle = PressState::Down;
            }
            (ElementState::Released, winit::event::MouseButton::Left) => match left {
                PressState::Down => *left = PressState::JustReleased,
                _ => *left = PressState::Released,
            },
            (ElementState::Released, winit::event::MouseButton::Right) => match right {
                PressState::Down => *right = PressState::JustReleased,
                _ => *right = PressState::Released,
            },
            (ElementState::Released, winit::event::MouseButton::Middle) => match middle {
                PressState::Down => *middle = PressState::JustReleased,
                _ => *middle = PressState::Released,
            },
            _ => {}
        }

        log::debug!("Mouse state: {:?}", self.mouse_state);
    }

    pub fn handle_device_event(&mut self, event: DeviceEvent) {
        match event {
            DeviceEvent::MouseMotion { delta } => {
                if self.mouse_state.position.is_some() {
                    self.mouse_state.motion = delta;
                }
            }
            _ => {}
        }
    }

    pub fn keys_as_axis(&self, low: Keys, high: Keys) -> f32 {
        let low_state = self
            .keyboard_state
            .get(&low)
            .unwrap_or(&PressState::Released);

        let high_state = self
            .keyboard_state
            .get(&high)
            .unwrap_or(&PressState::Released);

        match (low_state, high_state) {
            (PressState::Down, PressState::Released | PressState::JustReleased) => -1.0,
            (PressState::Released | PressState::JustReleased, PressState::Down) => 1.0,
            _ => 0.0,
        }
    }

    fn handle_key(&mut self, state: ElementState, key: Keys) {
        match state {
            ElementState::Pressed => {
                if key == Keys::F8 {
                    println!("F8 is now down!");
                }
                self.keyboard_state.insert(key, PressState::Down);
            }
            ElementState::Released => {
                let Some(key_state) = self.keyboard_state.get_mut(&key) else {
                    return;
                };

                match key_state {
                    PressState::Down => {
                        if key == Keys::F8 {
                            println!("F8 is now JustReleased");
                        }
                        *key_state = PressState::JustReleased;
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::input::{Input, Keys};
    use winit::event::ElementState;
    use winit::keyboard::{KeyCode, PhysicalKey};

    #[test]
    fn test_keyboard_input() {
        let mut input_state = Input::default();

        input_state.handle_keypress(ElementState::Pressed, PhysicalKey::Code(KeyCode::KeyA));
        assert!(input_state.is_pressed(Keys::A));
        input_state.reset_input_state();

        input_state.handle_keypress(ElementState::Released, PhysicalKey::Code(KeyCode::KeyA));
        assert!(input_state.is_pressed(Keys::A));
        assert!(input_state.just_released(Keys::A));
        input_state.reset_input_state();
        assert!(!input_state.is_pressed(Keys::A));
        assert!(!input_state.just_released(Keys::A));
    }

    #[test]
    fn test_keys_as_axis() {
        let mut input_state = Input::default();

        input_state.handle_keypress(ElementState::Pressed, PhysicalKey::Code(KeyCode::KeyA));
        let axis = input_state.keys_as_axis(Keys::A, Keys::D);
        assert_eq!(axis, -1.0);
    }
}
