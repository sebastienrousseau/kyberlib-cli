// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! FIPS 203 ML-KEM CLI with an interactive `petitcarnets` TUI.

use kyberlib::{KemCore, MlKem1024, MlKem512, MlKem768};
use petitcarnets as tea;
use petitcarnets::style::{join_horizontal, Border, Color, Position, Style};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParamSet {
    MlKem512,
    MlKem768,
    MlKem1024,
}

impl ParamSet {
    const ALL: [Self; 3] = [Self::MlKem512, Self::MlKem768, Self::MlKem1024];

    fn label(self) -> &'static str {
        match self {
            Self::MlKem512 => "ML-KEM-512",
            Self::MlKem768 => "ML-KEM-768",
            Self::MlKem1024 => "ML-KEM-1024",
        }
    }

    fn sizes(self) -> (usize, usize, usize) {
        match self {
            Self::MlKem512 => (800, 1632, 768),
            Self::MlKem768 => (1184, 2400, 1088),
            Self::MlKem1024 => (1568, 3168, 1568),
        }
    }

    fn next(self) -> Self {
        match self {
            Self::MlKem512 => Self::MlKem768,
            Self::MlKem768 => Self::MlKem1024,
            Self::MlKem1024 => Self::MlKem512,
        }
    }

    fn prev(self) -> Self {
        match self {
            Self::MlKem512 => Self::MlKem1024,
            Self::MlKem768 => Self::MlKem512,
            Self::MlKem1024 => Self::MlKem768,
        }
    }
}

struct TuiModel {
    param: ParamSet,
    verified: Option<bool>,
    ss_preview: String,
    runs: u32,
}

impl TuiModel {
    fn hex_prefix(bytes: &[u8]) -> String {
        bytes[..8].iter().map(|b| format!("{b:02x}")).collect()
    }

    fn run_handshake(&mut self) {
        let mut rng = rand::thread_rng();
        let (ok, hex) = match self.param {
            ParamSet::MlKem512 => {
                let (dk, ek) = MlKem512::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                (ss_a == ss_b, Self::hex_prefix(ss_a.as_bytes()))
            }
            ParamSet::MlKem768 => {
                let (dk, ek) = MlKem768::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                (ss_a == ss_b, Self::hex_prefix(ss_a.as_bytes()))
            }
            ParamSet::MlKem1024 => {
                let (dk, ek) = MlKem1024::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                (ss_a == ss_b, Self::hex_prefix(ss_a.as_bytes()))
            }
        };
        self.verified = Some(ok);
        self.ss_preview = hex;
        self.runs += 1;
    }
}

impl tea::Model for TuiModel {
    type Msg = ();

    fn update(&mut self, msg: tea::Msg<()>) -> tea::Cmd<()> {
        match msg {
            tea::Msg::KeyPress(k) if k == "q" || k == "esc" || k == "ctrl+c" => return tea::quit(),
            tea::Msg::KeyPress(k) if k == "tab" || k == "right" || k == "l" => {
                self.param = self.param.next();
            }
            tea::Msg::KeyPress(k) if k == "left" || k == "h" => {
                self.param = self.param.prev();
            }
            tea::Msg::KeyPress(k) if k == "enter" || k == "g" || k == " " => {
                self.run_handshake();
            }
            _ => {}
        }
        tea::Cmd::none()
    }

    fn view(&self) -> tea::View {
        let header = Style::new()
            .bold(true)
            .foreground(Color::Palette(39))
            .render("kyberlib-cli · FIPS 203 ML-KEM Workbench");

        let cards: Vec<String> = ParamSet::ALL
            .iter()
            .map(|&p| {
                let (ek, dk, ct) = p.sizes();
                let body = format!("{}\nek:{ek}B  ct:{ct}B\ndk:{dk}B", p.label());
                let style = if p == self.param {
                    Style::new()
                        .width(20)
                        .height(5)
                        .border(Border::ROUNDED)
                        .border_foreground(Color::Palette(39))
                        .foreground(Color::Palette(255))
                        .bold(true)
                } else {
                    Style::new()
                        .width(20)
                        .height(5)
                        .border(Border::NORMAL)
                        .border_foreground(Color::Palette(240))
                        .foreground(Color::Palette(245))
                };
                style.render(&body)
            })
            .collect();
        let card_refs: Vec<&str> = cards.iter().map(String::as_str).collect();
        let selector = join_horizontal(Position::TOP, &card_refs);

        let status_line = match self.verified {
            Some(true) => Style::new()
                .bold(true)
                .foreground(Color::Palette(42))
                .render(&format!(
                    "PASS  {}  ss[0..8]={}…  (run #{})",
                    self.param.label(),
                    self.ss_preview,
                    self.runs
                )),
            Some(false) => Style::new()
                .bold(true)
                .foreground(Color::Palette(196))
                .render("FAIL  shared secret mismatch"),
            None => Style::new()
                .foreground(Color::Palette(244))
                .render("Press Enter or g to generate keypair, encapsulate, and verify"),
        };

        let output_box = Style::new()
            .width(62)
            .border(Border::ROUNDED)
            .border_foreground(Color::Palette(69))
            .render(&status_line);

        let help = Style::new()
            .foreground(Color::Palette(241))
            .render("tab / ← / →  parameter set   ·   enter / g  run handshake   ·   q  quit");

        format!("\n  {header}\n\n{selector}\n\n{output_box}\n\n  {help}\n").into()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("tui") {
        let model = TuiModel {
            param: ParamSet::MlKem768,
            verified: None,
            ss_preview: String::new(),
            runs: 0,
        };
        if let Err(err) = tea::Program::new(model).run() {
            eprintln!("TUI error: {err}");
            std::process::exit(1);
        }
        return;
    }

    let mut rng = rand::thread_rng();
    let (dk, ek) = MlKem768::generate(&mut rng).expect("keygen");
    let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
    let ss_b = dk.decapsulate(&ct);
    assert_eq!(ss_a, ss_b);
    println!(
        "ML-KEM-768 keypair + handshake verified (run `kyberlib-cli tui` for interactive TUI)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tui_model_runs_handshake_for_all_params() {
        let mut model = TuiModel {
            param: ParamSet::MlKem512,
            verified: None,
            ss_preview: String::new(),
            runs: 0,
        };
        for _ in 0..3 {
            model.run_handshake();
            assert_eq!(model.verified, Some(true));
            assert_eq!(model.ss_preview.len(), 16);
            model.param = model.param.next();
        }
        assert_eq!(model.runs, 3);
    }
}
