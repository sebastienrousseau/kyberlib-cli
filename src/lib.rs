// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The code behind the `kyberlib-cli` binary: argument dispatch, the
//! default ML-KEM-768 round trip and the interactive `petitcarnets` TUI.
//! It is a library so the fuzz target can call it; it is not published.

#![forbid(unsafe_code)]

use kyberlib::{KemCore, MlKem1024, MlKem512, MlKem768};
/// The terminal UI crate, re-exported so the fuzz target can build key presses.
pub use petitcarnets as tea;
use petitcarnets::style::{join_horizontal, Border, Color, Position, Style};

/// An ML-KEM parameter set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamSet {
    /// ML-KEM-512.
    MlKem512,
    /// ML-KEM-768.
    MlKem768,
    /// ML-KEM-1024.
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

/// The state of the interactive terminal UI.
pub struct TuiModel {
    param: ParamSet,
    verified: Option<bool>,
    ss_preview: String,
    runs: u32,
}

impl TuiModel {
    /// A model with ML-KEM-768 selected and no run yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            param: ParamSet::MlKem768,
            verified: None,
            ss_preview: String::new(),
            runs: 0,
        }
    }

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
            },
            ParamSet::MlKem768 => {
                let (dk, ek) = MlKem768::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                (ss_a == ss_b, Self::hex_prefix(ss_a.as_bytes()))
            },
            ParamSet::MlKem1024 => {
                let (dk, ek) = MlKem1024::generate(&mut rng).expect("keygen");
                let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
                let ss_b = dk.decapsulate(&ct);
                (ss_a == ss_b, Self::hex_prefix(ss_a.as_bytes()))
            },
        };
        self.verified = Some(ok);
        self.ss_preview = hex;
        self.runs += 1;
    }
}

const QUIT_KEYS: [&str; 3] = ["q", "esc", "ctrl+c"];
const NEXT_KEYS: [&str; 3] = ["tab", "right", "l"];
const PREV_KEYS: [&str; 2] = ["left", "h"];
const RUN_KEYS: [&str; 3] = ["enter", "g", "space"];

/// Whether `key` is written as any of `names`, as `petitcarnets` names keys.
fn is_any(key: &tea::Key, names: &[&str]) -> bool {
    names.iter().any(|name| key == name)
}

impl TuiModel {
    fn card(&self, p: ParamSet) -> String {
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
    }

    fn status_line(&self) -> String {
        match self.verified {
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
        }
    }
}

impl Default for TuiModel {
    fn default() -> Self {
        Self::new()
    }
}

impl tea::Model for TuiModel {
    type Msg = ();

    fn update(&mut self, msg: tea::Msg<()>) -> tea::Cmd<()> {
        let tea::Msg::KeyPress(k) = msg else {
            return tea::Cmd::none();
        };
        if is_any(&k, &QUIT_KEYS) {
            return tea::quit();
        }
        if is_any(&k, &NEXT_KEYS) {
            self.param = self.param.next();
        } else if is_any(&k, &PREV_KEYS) {
            self.param = self.param.prev();
        } else if is_any(&k, &RUN_KEYS) {
            self.run_handshake();
        }
        tea::Cmd::none()
    }

    fn view(&self) -> tea::View {
        let header = Style::new()
            .bold(true)
            .foreground(Color::Palette(39))
            .render("kyberlib-cli · FIPS 203 ML-KEM Workbench");

        let cards: Vec<String> = ParamSet::ALL.iter().map(|&p| self.card(p)).collect();
        let card_refs: Vec<&str> = cards.iter().map(String::as_str).collect();
        let selector = join_horizontal(Position::TOP, &card_refs);
        let status_line = self.status_line();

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

/// What the binary does, chosen from its command-line arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One ML-KEM-768 round trip and one line of output.
    Default,
    /// The interactive terminal UI.
    Tui,
    /// The help text.
    Help,
    /// The name and the version.
    Version,
}

/// The text that `--help` prints. `tests/man.rs` compares it with the
/// manual page, `man/kyberlib-cli.1`.
pub const HELP: &str = "\
Try the ML-KEM key exchange in a terminal.

Usage: kyberlib-cli [tui]

Without an argument, run one ML-KEM-768 round trip and print one line.

Arguments:
  tui            Open the interactive terminal UI

Options:
  -h, --help     Print this help
  -V, --version  Print the version
";

/// Chooses the mode from the full argument list, program name first:
/// `tui`, `--help` (`-h`) or `--version` (`-V`) as the first argument
/// selects its mode, and anything else, including no arguments, selects
/// [`Mode::Default`].
pub fn parse_mode<S: AsRef<str>>(args: &[S]) -> Mode {
    match args.get(1).map(AsRef::as_ref) {
        Some("tui") => Mode::Tui,
        Some("-h" | "--help") => Mode::Help,
        Some("-V" | "--version") => Mode::Version,
        _ => Mode::Default,
    }
}

/// The message printed after a successful default-mode round trip.
pub const DEFAULT_OK: &str =
    "ML-KEM-768 keypair + handshake verified (run `kyberlib-cli tui` for interactive TUI)";

/// Runs one ML-KEM-768 round trip and reports whether both shared secrets match.
#[must_use]
pub fn default_round_trip() -> bool {
    let mut rng = rand::thread_rng();
    let (dk, ek) = MlKem768::generate(&mut rng).expect("keygen");
    let (ct, ss_a) = ek.encapsulate(&mut rng).expect("encap");
    let ss_b = dk.decapsulate(&ct);
    ss_a == ss_b
}

#[cfg(test)]
mod tests {
    use super::*;
    use tea::Model as _;
    use tea::{Key, KeyCode};

    fn press(model: &mut TuiModel, key: Key) -> tea::Cmd<()> {
        model.update(tea::Msg::KeyPress(key))
    }

    #[test]
    fn tui_model_runs_handshake_for_all_params() {
        let mut model = TuiModel::new();
        model.param = ParamSet::MlKem512;
        for _ in 0..3 {
            model.run_handshake();
            assert_eq!(model.verified, Some(true));
            assert_eq!(model.ss_preview.len(), 16);
            model.param = model.param.next();
        }
        assert_eq!(model.runs, 3);
    }

    #[test]
    fn only_tui_as_first_argument_selects_the_tui() {
        assert_eq!(parse_mode::<&str>(&[]), Mode::Default);
        assert_eq!(parse_mode(&["kyberlib-cli"]), Mode::Default);
        assert_eq!(parse_mode(&["kyberlib-cli", "tui"]), Mode::Tui);
        assert_eq!(parse_mode(&["kyberlib-cli", "tui", "x"]), Mode::Tui);
        assert_eq!(parse_mode(&["kyberlib-cli", "TUI"]), Mode::Default);
        assert_eq!(
            parse_mode(&["kyberlib-cli", "keygen", "tui"]),
            Mode::Default
        );
        assert_eq!(parse_mode(&["tui"]), Mode::Default);
        assert_eq!(TuiModel::default().param, ParamSet::MlKem768);
    }

    #[test]
    fn help_and_version_count_as_first_argument_only() {
        for flag in ["-h", "--help"] {
            assert_eq!(parse_mode(&["kyberlib-cli", flag]), Mode::Help);
        }
        for flag in ["-V", "--version"] {
            assert_eq!(parse_mode(&["kyberlib-cli", flag]), Mode::Version);
        }
        assert_eq!(
            parse_mode(&["kyberlib-cli", "keygen", "--help"]),
            Mode::Default
        );
    }

    #[test]
    fn default_round_trip_matches() {
        assert!(default_round_trip());
        assert!(DEFAULT_OK.starts_with("ML-KEM-768"));
    }

    #[test]
    fn next_and_prev_cycle_through_all_sets() {
        for p in ParamSet::ALL {
            assert!(p.next() != p);
            assert!(p.next().prev() == p);
            assert!(p.next().next().next() == p);
        }
    }

    #[test]
    fn labels_and_sizes_match_fips_203() {
        let expected = [
            ("ML-KEM-512", (800, 1632, 768)),
            ("ML-KEM-768", (1184, 2400, 1088)),
            ("ML-KEM-1024", (1568, 3168, 1568)),
        ];
        for (p, (label, sizes)) in ParamSet::ALL.into_iter().zip(expected) {
            assert_eq!(p.label(), label);
            assert_eq!(p.sizes(), sizes);
        }
    }

    #[test]
    fn hex_prefix_is_first_eight_bytes() {
        let bytes: Vec<u8> = (0u8..32).collect();
        assert_eq!(TuiModel::hex_prefix(&bytes), "0001020304050607");
    }

    #[test]
    fn navigation_keys_change_the_parameter_set() {
        let mut model = TuiModel::new();
        for key in [
            Key::new(KeyCode::Tab),
            Key::new(KeyCode::Right),
            Key::char('l'),
        ] {
            let before = model.param;
            assert!(press(&mut model, key).is_none());
            assert!(model.param == before.next());
        }
        for key in [Key::new(KeyCode::Left), Key::char('h')] {
            let before = model.param;
            assert!(press(&mut model, key).is_none());
            assert!(model.param == before.prev());
        }
        assert_eq!(model.runs, 0);
    }

    #[test]
    fn run_keys_perform_a_handshake() {
        let mut model = TuiModel::new();
        for key in [Key::new(KeyCode::Enter), Key::char('g'), Key::char(' ')] {
            assert!(press(&mut model, key).is_none());
        }
        assert_eq!(model.runs, 3);
        assert_eq!(model.verified, Some(true));
    }

    #[test]
    fn quit_keys_return_a_command() {
        for key in [Key::char('q'), Key::new(KeyCode::Esc), Key::ctrl('c')] {
            let mut model = TuiModel::new();
            assert!(!press(&mut model, key).is_none());
        }
    }

    #[test]
    fn other_keys_are_ignored() {
        let mut model = TuiModel::new();
        assert!(press(&mut model, Key::char('x')).is_none());
        assert!(model.param == ParamSet::MlKem768);
        assert_eq!(model.runs, 0);
        assert!(model.update(tea::Msg::Focus).is_none());
    }

    #[test]
    fn view_shows_prompt_pass_and_fail() {
        let mut model = TuiModel::new();
        let idle = model.view().content;
        assert!(idle.contains("Press Enter or g"));
        for p in ParamSet::ALL {
            assert!(idle.contains(p.label()));
        }

        model.run_handshake();
        let pass = model.view().content;
        assert!(pass.contains("PASS"));
        assert!(pass.contains(&model.ss_preview));

        model.verified = Some(false);
        assert!(model
            .view()
            .content
            .contains("FAIL  shared secret mismatch"));
    }
}
