// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! FIPS 203 ML-KEM CLI with an interactive `petitcarnets` TUI.

#![forbid(unsafe_code)]

use kyberlib_cli::{default_round_trip, parse_mode, tea, Mode, TuiModel, DEFAULT_OK, HELP};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match parse_mode(&args) {
        Mode::Tui => {
            if let Err(err) = tea::Program::new(TuiModel::new()).run() {
                eprintln!("TUI error: {err}");
                std::process::exit(1);
            }
        },
        Mode::Default => {
            assert!(default_round_trip(), "shared secret mismatch");
            println!("{DEFAULT_OK}");
        },
        Mode::Help => print!("{HELP}"),
        Mode::Version => println!("kyberlib-cli {}", env!("CARGO_PKG_VERSION")),
    }
}
