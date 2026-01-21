use enigo::{Enigo, Key, Keyboard, Settings};
use std::thread;
use std::time::Duration;

pub fn type_text(text: &str) {
    // Small delay to ensure we're typing to the right window
    thread::sleep(Duration::from_millis(50));

    let mut enigo = Enigo::new(&Settings::default()).unwrap();

    // Type the text character by character
    for c in text.chars() {
        enigo.text(&c.to_string()).unwrap();
        // Small delay between characters for reliability
        thread::sleep(Duration::from_millis(5));
    }
}

#[allow(dead_code)]
pub fn type_text_and_submit(text: &str) {
    type_text(text);

    // Press Enter to submit
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    thread::sleep(Duration::from_millis(50));
    enigo.key(Key::Return, enigo::Direction::Click).unwrap();
}
