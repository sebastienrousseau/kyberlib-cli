// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The manual page `man/kyberlib-cli.1` says what the program does.
//!
//! `kyberlib-cli` reads its own arguments, so nothing can generate the page. These
//! tests compare it with `kyberlib-cli --help`, both ways.

use std::collections::BTreeSet;
use std::process::Command;

const PAGE: &str = include_str!("../man/kyberlib-cli.1");

/// Runs `kyberlib-cli` and returns what it prints; it must end with 0 and be
/// silent on the standard error.
fn stdout_of(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_kyberlib-cli"))
        .args(args)
        .output()
        .expect("kyberlib-cli should run");
    assert!(out.status.success(), "kyberlib-cli {args:?}: {out:?}");
    assert!(out.stderr.is_empty(), "kyberlib-cli {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The arguments and options that a help text lists, each as it is written
/// there, such as `-h, --help`.
fn listed_in_help(help: &str) -> BTreeSet<String> {
    help.lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter_map(|line| line.trim_start().split("  ").next())
        .map(str::to_string)
        .collect()
}

/// The lines of one section of the page.
fn section(name: &str) -> Vec<&'static str> {
    PAGE.lines()
        .skip_while(|line| *line != format!(".SH {name}"))
        .skip(1)
        .take_while(|line| !line.starts_with(".SH "))
        .collect()
}

/// The arguments and options that the page lists: the line after each
/// `.TP`, without its fonts.
fn listed_in_page() -> BTreeSet<String> {
    ["ARGUMENTS", "OPTIONS"]
        .into_iter()
        .flat_map(|name| {
            let lines = section(name);
            lines
                .windows(2)
                .filter(|pair| pair[0] == ".TP")
                .map(|pair| plain(pair[1]))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A line of the page without its fonts and escapes.
fn plain(line: &str) -> String {
    line.replace("\\fB", "")
        .replace("\\fI", "")
        .replace("\\fR", "")
        .replace("\\-", "-")
        .replace("\\(ga", "`")
}

#[test]
fn page_and_help_list_the_same() {
    let help = listed_in_help(&stdout_of(&["--help"]));
    assert!(help.contains("-h, --help"), "help was: {help:?}");
    assert_eq!(listed_in_page(), help);
}

#[test]
fn page_names_the_version_of_the_program() {
    let version = stdout_of(&["--version"]);
    assert_eq!(
        version,
        format!("kyberlib-cli {}\n", env!("CARGO_PKG_VERSION"))
    );
    let title = PAGE.lines().find(|l| l.starts_with(".TH ")).unwrap();
    assert!(
        title.contains(&format!("\"{}\"", version.trim_end())),
        "title was: {title}"
    );
}

/// The example of the page is what the program prints.
#[test]
fn page_shows_the_line_that_the_program_prints() {
    let shown: Vec<String> = section("EXAMPLES")
        .into_iter()
        .skip_while(|line| *line != ".EX")
        .skip(1)
        .take_while(|line| *line != ".EE")
        .map(plain)
        .collect();
    let printed = stdout_of(&[]);
    assert_eq!(shown, ["$ kyberlib-cli", printed.trim_end()]);
}
