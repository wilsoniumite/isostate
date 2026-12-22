//! From the window's keys to those the screens know.

use ui::{Button, KeyName};
use winit::event::{KeyEvent, MouseButton, MouseScrollDelta};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

pub fn key(event: &KeyEvent) -> Option<KeyName> {
    match &event.logical_key {
        Key::Named(named) => name_of(*named),
        Key::Character(text) => match text.chars().next()? {
            '+' => Some(KeyName::Plus),
            // The same key without Shift, on most keyboards.
            '=' => Some(KeyName::Plus),
            '-' | '_' => Some(KeyName::Minus),
            ' ' => Some(KeyName::Space),
            // W A S D are where the hand lies, and Ctrl+Z is a letter that is written on a
            // key. Where the letters are Latin both follow what is written; elsewhere the
            // place of the key says which one is meant.
            c if c.is_ascii() => Some(KeyName::Letter(c.to_ascii_lowercase())),
            _ => by_place(event.physical_key).map(KeyName::Letter),
        },
        _ => by_place(event.physical_key).map(KeyName::Letter),
    }
}

fn name_of(named: NamedKey) -> Option<KeyName> {
    Some(match named {
        NamedKey::Space => KeyName::Space,
        NamedKey::Enter => KeyName::Enter,
        NamedKey::Escape => KeyName::Escape,
        NamedKey::Tab => KeyName::Tab,
        NamedKey::Backspace => KeyName::Back,
        NamedKey::Delete => KeyName::Delete,
        NamedKey::ArrowUp => KeyName::Up,
        NamedKey::ArrowDown => KeyName::Down,
        NamedKey::ArrowLeft => KeyName::Left,
        NamedKey::ArrowRight => KeyName::Right,
        NamedKey::Home => KeyName::Home,
        NamedKey::End => KeyName::End,
        NamedKey::F1 => KeyName::F(1),
        NamedKey::F2 => KeyName::F(2),
        NamedKey::F3 => KeyName::F(3),
        NamedKey::F4 => KeyName::F(4),
        NamedKey::F5 => KeyName::F(5),
        NamedKey::F6 => KeyName::F(6),
        NamedKey::F7 => KeyName::F(7),
        NamedKey::F8 => KeyName::F(8),
        NamedKey::F9 => KeyName::F(9),
        NamedKey::F10 => KeyName::F(10),
        NamedKey::F11 => KeyName::F(11),
        NamedKey::F12 => KeyName::F(12),
        _ => return None,
    })
}

fn by_place(key: PhysicalKey) -> Option<char> {
    let PhysicalKey::Code(code) = key else { return None };
    Some(match code {
        KeyCode::KeyA => 'a',
        KeyCode::KeyB => 'b',
        KeyCode::KeyC => 'c',
        KeyCode::KeyD => 'd',
        KeyCode::KeyE => 'e',
        KeyCode::KeyF => 'f',
        KeyCode::KeyG => 'g',
        KeyCode::KeyH => 'h',
        KeyCode::KeyI => 'i',
        KeyCode::KeyJ => 'j',
        KeyCode::KeyK => 'k',
        KeyCode::KeyL => 'l',
        KeyCode::KeyM => 'm',
        KeyCode::KeyN => 'n',
        KeyCode::KeyO => 'o',
        KeyCode::KeyP => 'p',
        KeyCode::KeyQ => 'q',
        KeyCode::KeyR => 'r',
        KeyCode::KeyS => 's',
        KeyCode::KeyT => 't',
        KeyCode::KeyU => 'u',
        KeyCode::KeyV => 'v',
        KeyCode::KeyW => 'w',
        KeyCode::KeyX => 'x',
        KeyCode::KeyY => 'y',
        KeyCode::KeyZ => 'z',
        _ => return None,
    })
}

/// Held down, a key that types or steps goes on doing so. One that switches something, such
/// as play and pause, must not flutter.
pub fn repeats(key: KeyName) -> bool {
    matches!(key, KeyName::Back | KeyName::Delete | KeyName::Up | KeyName::Down | KeyName::Left | KeyName::Right | KeyName::Home | KeyName::End | KeyName::Plus | KeyName::Minus)
}

/// What a key puts into a line of text, if anything.
pub fn typed(event: &KeyEvent, command: bool) -> Option<String> {
    if command { return None; }
    let text: String = event.text.as_ref()?.chars().filter(|c| !c.is_control()).collect();
    (!text.is_empty()).then_some(text)
}

pub fn button(button: MouseButton) -> Option<Button> {
    match button {
        MouseButton::Left => Some(Button::Left),
        MouseButton::Right => Some(Button::Right),
        MouseButton::Middle => Some(Button::Middle),
        _ => None,
    }
}

/// Notches of a wheel. A touchpad counts in dots, of which about forty make a notch.
pub fn wheel(delta: MouseScrollDelta, scale: f64) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y,
        MouseScrollDelta::PixelDelta(by) => (by.y / (40.0 * scale)) as f32,
    }
}
