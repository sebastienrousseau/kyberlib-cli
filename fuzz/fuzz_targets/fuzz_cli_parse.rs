// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Fuzzes kyberlib-cli's own input handling: argument dispatch, and key
//! presses fed to the TUI model, which must never report a mismatched
//! shared secret or panic.

#![no_main]

use kyberlib_cli::tea::{self, Key, KeyCode, Model as _};
use kyberlib_cli::{parse_mode, TuiModel};
use libfuzzer_sys::fuzz_target;

/// Bounds the key presses per input: Enter, g and Space each run an
/// ML-KEM round trip.
const MAX_KEYS: usize = 64;

fn key_for(byte: u8) -> Key {
    match byte {
        0 => Key::new(KeyCode::Tab),
        1 => Key::new(KeyCode::Right),
        2 => Key::new(KeyCode::Left),
        3 => Key::new(KeyCode::Enter),
        4 => Key::new(KeyCode::Esc),
        5 => Key::ctrl('c'),
        _ => Key::char(char::from(byte)),
    }
}

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let args: Vec<&str> = text.split('\0').collect();
    let _ = parse_mode(&args);

    let mut model = TuiModel::new();
    for &byte in data.iter().take(MAX_KEYS) {
        let cmd = model.update(tea::Msg::KeyPress(key_for(byte)));
        assert!(!model.view().content.contains("FAIL"));
        if !cmd.is_none() {
            break;
        }
    }
});
