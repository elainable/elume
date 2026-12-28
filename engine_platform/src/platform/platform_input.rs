use std::collections::HashSet;

use winit::event::{ElementState, Ime, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;

use engine_common::vector::Vec2;

pub use winit::event::MouseButton;
pub use winit::keyboard::KeyCode as Key;

const PIXELS_PER_LINE: f32 = 16.0;

/// Keyboard and mouse state for this frame.
///
/// Keys are physical positions, independent of the keyboard layout.
/// `pressed`, `repeated`, `released`, `wheel` and `text` hold only what
/// happened this frame.
#[derive(Default)]
pub struct PlatformInput {
    /// Logical pixels
    pub mouse: Vec2,
    /// Lines
    pub wheel: Vec2,
    /// Typed or committed by the IME, without control characters
    pub text: String,
    /// What the IME is still composing, kept until it commits
    pub composition: String,
    keys_down: HashSet<Key>,
    keys_pressed: HashSet<Key>,
    keys_repeated: HashSet<Key>,
    keys_released: HashSet<Key>,
    buttons_down: HashSet<MouseButton>,
    buttons_pressed: HashSet<MouseButton>,
    buttons_released: HashSet<MouseButton>,
}

impl PlatformInput {
    pub fn down(&self, key: Key) -> bool {
        self.keys_down.contains(&key)
    }

    pub fn pressed(&self, key: Key) -> bool {
        self.keys_pressed.contains(&key)
    }

    /// Pressed this frame, or repeated by the system while held.
    pub fn repeated(&self, key: Key) -> bool {
        self.keys_repeated.contains(&key)
    }

    pub fn released(&self, key: Key) -> bool {
        self.keys_released.contains(&key)
    }

    pub fn button_down(&self, button: MouseButton) -> bool {
        self.buttons_down.contains(&button)
    }

    pub fn button_pressed(&self, button: MouseButton) -> bool {
        self.buttons_pressed.contains(&button)
    }

    pub fn button_released(&self, button: MouseButton) -> bool {
        self.buttons_released.contains(&button)
    }

    pub(crate) fn handle(&mut self, event: &WindowEvent, scale: f64) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    self.key(key, event.state, event.repeat);
                }

                if event.state == ElementState::Pressed
                    && self.composition.is_empty()
                    && let Some(text) = &event.text
                {
                    self.type_text(text);
                }
            }
            WindowEvent::Ime(Ime::Preedit(text, _)) => {
                self.composition.clone_from(text);
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.composition.clear();
                self.type_text(text);
            }
            WindowEvent::Ime(Ime::Disabled) => self.composition.clear(),
            WindowEvent::MouseInput { state, button, .. } => {
                self.button(*button, *state);
            }
            WindowEvent::CursorMoved { position, .. } => {
                let position = position.to_logical::<f32>(scale);

                self.mouse = Vec2::new(position.x, position.y);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.wheel = self.wheel + wheel(*delta, scale);
            }
            WindowEvent::Focused(false) => self.release_all(),
            _ => {}
        }
    }

    pub(crate) fn end_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_repeated.clear();
        self.keys_released.clear();
        self.buttons_pressed.clear();
        self.buttons_released.clear();
        self.wheel = Vec2::default();
        self.text.clear();
    }

    fn key(&mut self, key: Key, state: ElementState, repeat: bool) {
        match state {
            ElementState::Pressed if !repeat => {
                self.keys_down.insert(key);
                self.keys_pressed.insert(key);
                self.keys_repeated.insert(key);
            }
            ElementState::Pressed => {
                self.keys_repeated.insert(key);
            }
            ElementState::Released => {
                self.keys_down.remove(&key);
                self.keys_released.insert(key);
            }
        }
    }

    fn type_text(&mut self, text: &str) {
        self.text.extend(text.chars().filter(|c| !c.is_control()));
    }

    fn button(&mut self, button: MouseButton, state: ElementState) {
        match state {
            ElementState::Pressed => {
                self.buttons_down.insert(button);
                self.buttons_pressed.insert(button);
            }
            ElementState::Released => {
                self.buttons_down.remove(&button);
                self.buttons_released.insert(button);
            }
        }
    }

    fn release_all(&mut self) {
        self.keys_released.extend(self.keys_down.drain());
        self.buttons_released.extend(self.buttons_down.drain());
    }
}

fn wheel(delta: MouseScrollDelta, scale: f64) -> Vec2 {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => Vec2::new(x, y),
        MouseScrollDelta::PixelDelta(position) => {
            let position = position.to_logical::<f32>(scale);

            Vec2::new(position.x, position.y) * (1.0 / PIXELS_PER_LINE)
        }
    }
}
