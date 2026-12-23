use std::fmt::Debug;
use std::time::Instant;
use glam::Vec2;
use nab_3l14::ToggleState;
use nab_3l14::utils::NoOpFmtDebug;
use sdl3::video::Window;
use super::{ButtonState, InputReader};

pub type MouseButton = sdl3::mouse::MouseButton;

#[derive(Debug, Default, Copy, Clone)]
pub struct MouseButtonState
{
    pub state: ButtonState,
    pub set_time: Option<Instant>,
}

const MAX_MOUSE_BUTTON_STATES: usize = 5;

#[derive(Debug)]
pub struct MouseState
{
    pub position: Vec2,
    pub position_delta: Vec2,
    pub wheel: Vec2,
    pub wheel_delta: Vec2,

    sdl_mouse: NoOpFmtDebug<sdl3::mouse::MouseUtil>,
    pub(super) buttons: [MouseButtonState; MAX_MOUSE_BUTTON_STATES], // L, M, R, X1, X2
}
impl MouseState
{
    pub(super) fn new(sdl_mouse_util: sdl3::mouse::MouseUtil) -> Self
    {
        Self
        {
            position: Vec2::ZERO,
            position_delta: Vec2::ZERO,
            wheel: Vec2::ZERO,
            wheel_delta: Vec2::ZERO,
            sdl_mouse: NoOpFmtDebug(sdl_mouse_util),
            buttons: [MouseButtonState::default(); MAX_MOUSE_BUTTON_STATES],
        }
    }

    // is this faster than updating this in pre-update?
    pub fn get_button(&self, button: MouseButton) -> MouseButtonState
    {
        self.buttons[mouse_button_index(button).expect("Unknown mouse button")]
    }

    pub fn set_capture(&self, state: ToggleState, window: &Window)
    {
        // todo: capture stack?

        let new_state = match state
        {
            ToggleState::Off => false,
            ToggleState::On => true,
            ToggleState::Toggle => !self.is_captured(window)
        };
        self.sdl_mouse.0.show_cursor(!new_state);
        self.sdl_mouse.0.set_relative_mouse_mode(window, new_state);
    }
    pub fn is_captured(&self, window: &Window) -> bool
    {
        self.sdl_mouse.0.relative_mouse_mode(window)
    }
}

pub(super) fn mouse_button_index(button: MouseButton) -> Option<usize>
{
    match button
    {
        MouseButton::Left => Some(0),
        MouseButton::Middle => Some(1),
        MouseButton::Right => Some(2),
        MouseButton::X1 => Some(3),
        MouseButton::X2 => Some(4),
        MouseButton::Unknown => None,
    }
}
impl InputReader for MouseState
{
    fn pre_update(&mut self)
    {
        self.position_delta = Vec2::ZERO;
        self.wheel_delta = Vec2::ZERO;

        for button in self.buttons.iter_mut()
        {
            match button.state
            {
                ButtonState::JustOn =>
                {
                    button.state = ButtonState::On;
                }
                ButtonState::JustOff =>
                {
                    button.state = ButtonState::Off;
                    button.set_time = None;
                }

                _ => {}
            }
        }
    }
}