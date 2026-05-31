use enigo::{Button, Enigo, Mouse, Settings};
use std::thread;
use std::time::Duration;

pub fn simulate_press(press_ms: u64) {
    let mut enigo = match Enigo::new(&Settings::default()) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("Failed to create Enigo instance: {:?}", err);
            return;
        }
    };

    if let Err(e) = enigo.button(Button::Left, enigo::Direction::Press) {
        eprintln!("mouse_down failed: {:?}", e);
        return;
    }

    thread::sleep(Duration::from_millis(press_ms));

    if let Err(e) = enigo.button(Button::Left, enigo::Direction::Release) {
        eprintln!("mouse_up failed: {:?}", e);
    }
}

pub fn get_mouse_position() -> Option<(i32, i32)> {
    let enigo = match Enigo::new(&Settings::default()) {
        Ok(e) => e,
        Err(_) => return None,
    };
    match enigo.location() {
        Ok((x, y)) => Some((x, y)),
        Err(_) => None,
    }
}
