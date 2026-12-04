// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! FIPS 203 ML-KEM CLI with an interactive `petitcarnets` TUI.

use kyberlib::{KemCore, MlKem1024, MlKem512, MlKem768};
use petitcarnets as tea;
use petitcarnets::style::{Color, Style};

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

    fn next(self) -> Self {
        match self {
            Self::MlKem512 => Self::MlKem768,
            Self::MlKem768 => Self::MlKem1024,
            Self::MlKem1024 => Self::MlKem512,
        }
    }
}

struct TuiModel {
    param: ParamSet,
    status: String,
}

impl TuiModel {
    fn run_handshake(&mut self) {
        let mut rng = rand::thread_rng();
        let ok = match self.param {
            ParamSet::MlKem512 => {
                let (dk, ek) = MlKem512::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                ss_a == ss_b
            }
            ParamSet::MlKem768 => {
                let (dk, ek) = MlKem768::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                ss_a == ss_b
            }
            ParamSet::MlKem1024 => {
                let (dk, ek) = MlKem1024::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                ss_a == ss_b
            }
        };
        self.status = if ok {
            format!("{} handshake verified (32-byte shared secret match)", self.param.label())
        } else {
            format!("{} handshake mismatch", self.param.label())
        };
    }
}

impl tea::Model for TuiModel {
    type Msg = ();

    fn update(&mut self, msg: tea::Msg<()>) -> tea::Cmd<()> {
        match msg {
            tea::Msg::KeyPress(k) if k == "q" || k == "esc" || k == "ctrl+c" => return tea::quit(),
            tea::Msg::KeyPress(k) if k == "tab" || k == "right" || k == "down" => {
                self.param = self.param.next();
            }
            tea::Msg::KeyPress(k) if k == "enter" || k == "g" => {
                self.run_handshake();
            }
            _ => {}
        }
        tea::Cmd::none()
    }

    fn view(&self) -> tea::View {
        let title = Style::new()
            .bold(true)
            .foreground(Color::Ansi(14))
            .render("kyberlib-cli — FIPS 203 ML-KEM");
        let params = ParamSet::ALL
            .iter()
            .map(|&p| {
                if p == self.param {
                    format!("[{}]", p.label())
                } else {
                    format!(" {} ", p.label())
                }
            })
            .collect::<Vec<_>>()
            .join("  ");
        format!(
            "{title}\n\nParameter set: {params}\nStatus: {}\n\nKeys: tab/arrows switch parameter set · enter/g run handshake · q quit\n",
            self.status
        )
        .into()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("tui") {
        let model = TuiModel {
            param: ParamSet::MlKem768,
            status: String::from("Ready — press enter or g to run ML-KEM handshake"),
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
    println!("ML-KEM-768 keypair + handshake verified (run `kyberlib-cli tui` for interactive mode)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tui_model_runs_handshake_for_all_params() {
        let mut model = TuiModel {
            param: ParamSet::MlKem512,
            status: String::new(),
        };
        for _ in 0..3 {
            model.run_handshake();
            assert!(model.status.contains("verified"));
            model.param = model.param.next();
        }
    }
}
