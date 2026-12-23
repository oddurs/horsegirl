//! Each command run as a process: its exit code, its standard output and its
//! standard error, and the files it writes.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn horsegirl() -> Command {
    Command::new(env!("CARGO_BIN_EXE_horsegirl"))
}

/// Runs `horsegirl` with `args` and `input` on standard input.
fn run(args: &[&str], input: &str) -> Output {
    let mut child = horsegirl()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let written = child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input.as_bytes());
    // A command that stops at a usage mistake reads no input and closes the pipe.
    match written {
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
        written => written.expect("the input is written"),
    }
    child.wait_with_output().expect("the binary ends")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// An empty directory of its own for one test.
fn scratch(test: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the directory is made");
    dir
}

/// Three errors, each with a safe fix, and lines that need none.
const FIXABLE: &str = "# the shop\nWeb app -> Payments\nPayments -> Bank\nOrders -> Paymnts\nC -> API@v2\nshow flwo\n";
// The E0412 typo fix is only suggested (ADR-253), so `fix` leaves `Paymnts`.
const FIXED: &str = "# the shop\nWeb app -> Payments\nPayments -> Bank\nOrders -> Paymnts\nC -> \"API@v2\"\nshow flow\n";

#[test]
fn every_help_fits_on_one_screen() {
    for command in [
        &[][..],
        &["spec"],
        &["check"],
        &["fix"],
        &["fmt"],
        &["add"],
        &["draw"],
        &["convert"],
        &["import"],
        &["import", "cargo"],
        &["diff"],
        &["describe"],
        &["query"],
        &["suggest"],
        &["verify"],
        &["theme"],
        &["mcp"],
    ] {
        let out = run(&[command, &["--help"]].concat(), "");
        assert_eq!(out.status.code(), Some(0), "{command:?}");
        let help = text(&out.stdout);
        assert!(help.starts_with("Usage: ") || command.is_empty(), "{help}");
        assert!(help.lines().count() <= 24, "{command:?}: {help}");
        let widest = help.lines().map(|line| line.chars().count()).max();
        assert!(widest <= Some(80), "{command:?}: {help}");
    }
}

#[test]
fn spec_prints_the_card() {
    let out = run(&["spec"], "");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout), horsegirl_core::SPEC);
}

#[test]
fn spec_with_an_argument_exits_2() {
    let out = run(&["spec", "flow"], "");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(text(&out.stdout), "");
    assert!(text(&out.stderr).contains("`flow`"));
}

#[test]
fn an_unknown_command_exits_2_and_names_it() {
    let out = horsegirl().arg("gallop").output().expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("`gallop`"));
}

mod fmt {
    use super::{horsegirl, text};
    use std::process::Output;

    fn run(args: &[&str], input: &str) -> Output {
        super::run(&[&["fmt"], args].concat(), input)
    }

    #[test]
    fn prints_the_canonical_form() {
        let out = run(&[], "A->B:  pay\n");
        assert!(out.status.success());
        assert_eq!(text(&out.stdout), "A -> B: pay\n");
    }

    #[test]
    fn reads_a_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/checkout.horse");
        let out = horsegirl()
            .args(["fmt", path])
            .output()
            .expect("the binary runs");
        assert!(out.status.success());
        assert_eq!(
            text(&out.stdout),
            include_str!("../../../examples/checkout.horse")
        );
    }

    #[test]
    fn check_exits_0_for_a_formatted_file() {
        let out = run(&["--check"], "A -> B\n");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "");
    }

    #[test]
    fn check_exits_1_when_the_file_would_change() {
        let out = run(&["--check"], "A->B\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        assert!(text(&out.stderr).contains("would change"));
    }

    #[test]
    fn an_error_in_the_file_exits_1_and_names_the_line() {
        let out = run(&[], "A -> B\nA -> -> B\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with("error[E0006]"), "{stderr}");
        assert!(stderr.contains("--> <stdin>:2:"), "{stderr}");
    }

    #[test]
    fn a_name_that_quotes_cannot_hold_exits_1_and_is_named() {
        for input in ["A { k: x\"y ?, a: b }\nC->D\n", "A { #a\"b }\nC->D\n"] {
            for args in [&["--check"][..], &[]] {
                let out = run(args, input);
                assert_eq!(out.status.code(), Some(1), "{input:?}");
                assert_eq!(text(&out.stdout), "");
                assert!(text(&out.stderr).contains("has no canonical form"));
            }
        }
        let out = run(&["--check"], "A { #a\"b }\n");
        assert!(text(&out.stderr).contains("`#a\"b`"));
    }

    fn write(test: &str, content: &str) -> (std::path::PathBuf, Output) {
        let path = super::scratch(test).join("a.horse");
        std::fs::write(&path, content).expect("the file is written");
        let out = horsegirl()
            .args(["fmt", "--write"])
            .arg(&path)
            .output()
            .expect("the binary runs");
        (path, out)
    }

    #[test]
    fn write_leaves_a_formatted_file_untouched() {
        let path = super::scratch("fmt_write_same").join("a.horse");
        std::fs::write(&path, "A -> B\n").expect("the file is written");
        let before = std::fs::metadata(&path).and_then(|m| m.modified());
        // A write, even of equal bytes, would move the time of change.
        std::thread::sleep(std::time::Duration::from_millis(50));
        let out = horsegirl()
            .args(["fmt", "--write"])
            .arg(&path)
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "A -> B\n");
        let after = std::fs::metadata(&path).and_then(|m| m.modified());
        assert_eq!(after.ok(), before.ok());
    }

    #[test]
    fn write_replaces_an_unformatted_file_with_the_fmt_output() {
        let (path, out) = write("fmt_write_change", "A->B:  pay\n");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "");
        let printed = run(&[], "A->B:  pay\n");
        assert_eq!(
            std::fs::read_to_string(&path).expect("read"),
            text(&printed.stdout)
        );
    }

    #[test]
    fn write_leaves_a_file_with_an_error_as_it_was_and_exits_1() {
        let source = "A -> B\nA -> -> B\n";
        let (path, out) = write("fmt_write_error", source);
        assert_eq!(out.status.code(), Some(1));
        assert!(text(&out.stderr).starts_with("error[E0006]"));
        assert_eq!(std::fs::read_to_string(&path).expect("read"), source);
    }

    #[test]
    fn write_needs_a_file_and_refuses_check() {
        assert_eq!(run(&["--write"], "A->B\n").status.code(), Some(2));
        let path = super::scratch("fmt_write_usage").join("a.horse");
        std::fs::write(&path, "A->B\n").expect("the file is written");
        let out = horsegirl()
            .args(["fmt", "--write", "--check"])
            .arg(&path)
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "A->B\n");
    }

    #[test]
    fn a_usage_mistake_exits_2() {
        assert_eq!(run(&["--bogus"], "").status.code(), Some(2));
        assert_eq!(run(&["a", "b"], "").status.code(), Some(2));
        assert_eq!(run(&["no/such/file"], "").status.code(), Some(2));
    }
}

mod check {
    use super::{FIXABLE, text};
    use horsegirl_core::check::check;
    use horsegirl_core::diagnostic::LineIndex;
    use std::process::Output;

    fn run(args: &[&str], input: &str) -> Output {
        super::run(&[&["check"], args].concat(), input)
    }

    #[test]
    fn a_clean_file_exits_0_and_says_so() {
        let out = run(&[], "A -> B\n");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            text(&out.stdout),
            "<stdin>: 0 errors, 0 warnings, 0 notes\n"
        );
        assert_eq!(text(&out.stderr), "");
    }

    #[test]
    fn a_warning_alone_exits_0() {
        let out = run(&[], "A -> B\nC\n");
        assert_eq!(out.status.code(), Some(0));
        let stdout = text(&out.stdout);
        assert!(stdout.starts_with("warning[W0107]"), "{stdout}");
        assert!(
            stdout.ends_with("<stdin>: 0 errors, 1 warning, 0 notes\n"),
            "{stdout}"
        );
    }

    #[test]
    fn an_error_exits_1_and_prints_each_diagnostic_with_its_fix() {
        let out = run(&[], FIXABLE);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        for code in ["E0412", "E0004", "E0300"] {
            assert!(stdout.contains(&format!("error[{code}]")), "{stdout}");
        }
        assert_eq!(stdout.matches("= safe fix:").count(), 2, "{stdout}");
        assert_eq!(stdout.matches("= suggested fix:").count(), 1, "{stdout}");
        assert!(stdout.contains("--> <stdin>:4:11"), "{stdout}");
        assert!(stdout.ends_with("\n<stdin>: 3 errors, 0 warnings, 0 notes\n"));
    }

    #[test]
    fn json_prints_one_object_per_line_and_nothing_else() {
        let out = run(&["--json"], FIXABLE);
        assert_eq!(out.status.code(), Some(1));
        let lines = LineIndex::new(FIXABLE);
        let expected: String = check(FIXABLE)
            .iter()
            .map(|d| d.to_json(&lines) + "\n")
            .collect();
        assert_eq!(text(&out.stdout), expected);
        assert_eq!(text(&out.stdout).lines().count(), 3);
    }

    #[test]
    fn json_for_a_clean_file_prints_nothing() {
        let out = run(&["--json"], "A -> B\n");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "");
    }

    #[test]
    fn reads_a_file_and_names_it() {
        let dir = crate::scratch("check_names_the_file");
        let file = dir.join("lone.horse");
        // `C` has no link, which is the file's one warning.
        std::fs::write(&file, "A -> B\nC\n").unwrap();
        let path = file.to_str().unwrap();
        let out = run(&[path], "");
        assert_eq!(out.status.code(), Some(0));
        let stdout = text(&out.stdout);
        assert!(stdout.contains(&format!("--> {path}:")), "{stdout}");
        assert!(
            stdout.ends_with(": 0 errors, 1 warning, 0 notes\n"),
            "{stdout}"
        );
    }

    #[test]
    fn a_usage_mistake_exits_2() {
        for args in [
            &["--bogus"][..],
            &["a", "b"],
            &["no/such/file"],
            &["--check"],
        ] {
            let out = run(args, "");
            assert_eq!(out.status.code(), Some(2), "{args:?}");
            assert_eq!(text(&out.stdout), "", "{args:?}");
        }
    }
}

mod fix {
    use super::{FIXABLE, FIXED, scratch, text};
    use std::process::Output;

    fn run(args: &[&str], input: &str) -> Output {
        super::run(&[&["fix"], args].concat(), input)
    }

    #[test]
    fn applies_every_safe_fix_to_standard_input() {
        let out = run(&[], FIXABLE);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), FIXED);
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with("error[E0412]"), "{stderr}");
        assert!(
            stderr.ends_with("<stdin>: 2 safe fixes applied; left: 1 error, 0 warnings, 0 notes\n"),
            "{stderr}"
        );
    }

    #[test]
    fn applies_a_safe_fix_that_appears_after_another() {
        // The N0101 fix overlaps the E0004 fix, so check gives it only after
        // the name is quoted.
        let out = run(&["--json"], "C --> API@v2\n");
        assert_eq!(text(&out.stdout), "C -> \"API@v2\"\n");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stderr), "");
        let out = run(&[], "C --> API@v2\n");
        assert_eq!(
            text(&out.stderr),
            "<stdin>: 2 safe fixes applied; left: 0 errors, 0 warnings, 0 notes\n"
        );
    }

    #[test]
    fn writes_a_file_in_place() {
        let path = scratch("fix_in_place").join("shop.horse");
        std::fs::write(&path, FIXABLE).unwrap();
        let out = run(&[path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), FIXED);
    }

    #[test]
    fn changes_nothing_that_no_safe_fix_names() {
        // Odd spacing, a comment, a guess and a warning: none has a safe fix.
        let source = "#  a comment\nA->B  ?\n\n  C\nD -> E: pay   later\n";
        let out = run(&[], source);
        assert_eq!(text(&out.stdout), source);
        assert_eq!(out.status.code(), Some(0));
        assert!(
            text(&out.stderr).contains("0 safe fixes applied; left: 0 errors, 1 warning, 1 note")
        );
    }

    #[test]
    fn an_error_with_no_safe_fix_is_left_and_exits_1() {
        // `Carl` is one edit from `Cart` and from `Card`, so it has no fix.
        let source = "A -> Cart\nCart -> B\nC -> Card\nCard -> D\nE -> Carl\n";
        let out = run(&[], source);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), source);
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with("error[E0412]"), "{stderr}");
        assert!(stderr.ends_with("0 safe fixes applied; left: 1 error, 0 warnings, 0 notes\n"));
    }

    #[test]
    fn json_prints_what_is_left_as_one_object_per_line() {
        let out = run(&["--json"], "A -> B\nA -> -> B\n");
        assert_eq!(out.status.code(), Some(1));
        let stderr = text(&out.stderr);
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(stderr.starts_with("{\"code\":\"E0006\""), "{stderr}");
        let out = run(&["--json"], FIXABLE);
        assert_eq!(out.status.code(), Some(1));
        let stderr = text(&out.stderr);
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(stderr.starts_with("{\"code\":\"E0412\""), "{stderr}");
    }

    #[test]
    fn a_usage_mistake_exits_2_and_touches_no_file() {
        for args in [
            &["--bogus"][..],
            &["a", "b"],
            &["no/such/file"],
            &["-o", "x"],
        ] {
            let out = run(args, FIXABLE);
            assert_eq!(out.status.code(), Some(2), "{args:?}");
            assert_eq!(text(&out.stdout), "", "{args:?}");
        }
    }
}

mod draw {
    use super::{FIXABLE, scratch, text};
    use std::process::Output;

    fn run(args: &[&str], input: &str) -> Output {
        super::run(&[&["draw"], args].concat(), input)
    }

    const SOURCE: &str = "Web app -> API gateway\nAPI gateway -> Orders\nshow flow\n";

    fn is_svg(picture: &str) {
        assert!(
            picture.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
            "{picture}"
        );
        assert!(picture.trim_end().ends_with("</svg>"), "{picture}");
    }

    #[test]
    fn writes_the_picture_beside_the_source() {
        let dir = scratch("draw_beside");
        let path = dir.join("shop.horse");
        std::fs::write(&path, SOURCE).unwrap();
        let out = run(&[path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "");
        let svg = dir.join("shop.svg");
        assert_eq!(
            text(&out.stderr),
            format!("horsegirl draw: wrote {}\n", svg.display())
        );
        let picture = std::fs::read_to_string(svg).unwrap();
        is_svg(&picture);
        assert!(picture.contains("<title>shop</title>"));
        assert!(picture.contains(">API gateway<"));
    }

    #[test]
    fn writes_to_the_path_after_o() {
        let dir = scratch("draw_o");
        let out_path = dir.join("picture.svg");
        let out = run(&["--to", "svg", "-o", out_path.to_str().unwrap()], SOURCE);
        assert_eq!(out.status.code(), Some(0));
        is_svg(&std::fs::read_to_string(out_path).unwrap());
    }

    #[test]
    fn prints_the_picture_for_standard_input_or_o_dash() {
        let stdin = run(&[], SOURCE);
        assert_eq!(stdin.status.code(), Some(0));
        is_svg(&text(&stdin.stdout));
        assert!(text(&stdin.stdout).contains("<title>diagram</title>"));
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/checkout.horse");
        let dash = run(&["-o", "-", path], "");
        assert_eq!(dash.status.code(), Some(0));
        is_svg(&text(&dash.stdout));
        // The file gives no diagnostic, so nothing is printed beside it.
        assert_eq!(text(&dash.stderr), "");
    }

    #[test]
    fn a_file_with_an_error_gives_no_picture_and_names_each_error() {
        let dir = scratch("draw_error");
        let path = dir.join("shop.horse");
        std::fs::write(&path, FIXABLE).unwrap();
        let out = run(&[path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        assert!(!dir.join("shop.svg").exists());
        let stderr = text(&out.stderr);
        for code in ["E0412", "E0004", "E0300"] {
            assert!(stderr.contains(&format!("error[{code}]")), "{stderr}");
        }
        assert!(
            stderr.contains("has 3 errors, so no picture was drawn"),
            "{stderr}"
        );
        let out = run(&["--json"], FIXABLE);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        let stderr = text(&out.stderr);
        let codes: Vec<&str> = stderr
            .lines()
            .map(|line| {
                assert!(
                    line.starts_with("{\"code\":\"") && line.ends_with('}'),
                    "not a JSON object: {line:?}"
                );
                &line[9..14]
            })
            .collect();
        assert_eq!(codes, ["E0412", "E0004", "E0300"], "{stderr}");
    }

    #[test]
    fn a_lens_this_version_does_not_draw_as_text_gives_no_picture() {
        let out = run(&["--to", "text"], "A -> B\nshow matrix\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        let stderr = text(&out.stderr);
        assert!(
            stderr.contains("error[E0302]")
                && stderr.contains("`show matrix`")
                && stderr.contains("draws as SVG only")
                && stderr.contains(" --> <stdin>:2:6"),
            "{stderr}"
        );
    }

    #[test]
    fn a_lens_this_version_does_not_draw_as_text_is_one_json_object_with_json() {
        let out = run(&["--to", "text", "--json"], "A -> B\nshow matrix\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        let stderr = text(&out.stderr);
        let lines: Vec<&str> = stderr.lines().collect();
        assert_eq!(lines.len(), 1, "{stderr}");
        assert!(
            lines[0].starts_with('{') && lines[0].contains(r#""code":"E0302""#),
            "{stderr}"
        );
        assert!(
            lines[0]
                .contains(r#""span":{"end":{"column":12,"line":2},"start":{"column":6,"line":2}}"#),
            "{stderr}"
        );
    }

    const TWO_SHOWS: &str = "A -> B\nshow flow\nshow flow of A\n";

    #[test]
    fn a_file_with_two_show_lines_writes_a_picture_for_each() {
        let dir = scratch("draw_two");
        let path = dir.join("shop.horse");
        std::fs::write(&path, TWO_SHOWS).unwrap();
        let out = run(&[path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0));
        let first = dir.join("shop-flow.svg");
        let second = dir.join("shop-flow-2.svg");
        assert_eq!(
            text(&out.stderr),
            format!(
                "horsegirl draw: wrote {}\nhorsegirl draw: wrote {}\n",
                first.display(),
                second.display()
            )
        );
        is_svg(&std::fs::read_to_string(first).unwrap());
        is_svg(&std::fs::read_to_string(second).unwrap());
        assert!(!dir.join("shop.svg").exists());
    }

    #[test]
    fn o_names_a_directory_for_several_pictures() {
        let dir = scratch("draw_two_o");
        let target = dir.join("pictures");
        let out = run(&["-o", target.to_str().unwrap()], TWO_SHOWS);
        assert_eq!(out.status.code(), Some(0));
        is_svg(&std::fs::read_to_string(target.join("diagram-flow.svg")).unwrap());
        is_svg(&std::fs::read_to_string(target.join("diagram-flow-2.svg")).unwrap());
    }

    #[test]
    fn several_pictures_do_not_go_to_standard_output() {
        for args in [&[][..], &["-o", "-"]] {
            let out = run(args, TWO_SHOWS);
            assert_eq!(out.status.code(), Some(2), "{args:?}");
            assert_eq!(text(&out.stdout), "");
            assert!(text(&out.stderr).contains("has 2 `show` lines"));
        }
    }

    #[test]
    fn a_second_show_line_of_a_lens_not_drawn_as_text_gives_e0302_and_no_picture() {
        let out = run(&["--to", "text"], "A -> B\nshow flow\nshow matrix\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        assert!(text(&out.stderr).contains(" --> <stdin>:3:6"));
    }

    #[test]
    fn a_file_with_no_show_line_is_drawn_through_flow() {
        let out = run(&[], "A -> B\n");
        assert_eq!(out.status.code(), Some(0));
        is_svg(&text(&out.stdout));
    }

    #[test]
    fn at_depth_1_draws_each_top_level_group_as_one_box() {
        let source =
            "A -> Orders\nOrders -> B\nServices { Orders, Payments }\nshow flow at depth 1\n";
        let out = run(&[], source);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let svg = text(&out.stdout);
        assert!(svg.contains("3 things, 0 groups and 2 links."), "{svg}");
        assert!(!svg.contains("Orders"), "{svg}");
    }

    #[test]
    fn where_draws_only_the_things_that_state_the_fact() {
        let source = "A -> B\nB -> C\nA, B { owner: Shop }\nshow flow where owner is Shop\n";
        let out = run(&[], source);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let svg = text(&out.stdout);
        assert!(svg.contains("2 things, 0 groups and 1 link."), "{svg}");
        let out = run(&[], &source.replace("Shop\n", "Nobody\n"));
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        assert!(
            text(&out.stderr).contains("error[E0304]"),
            "{}",
            text(&out.stderr)
        );
    }

    #[test]
    fn a_usage_mistake_exits_2_and_writes_no_picture() {
        let dir = scratch("draw_usage");
        let path = dir.join("shop.svg");
        std::fs::write(&path, SOURCE).unwrap();
        let file = path.to_str().unwrap();
        for args in [
            &["--to", "png", "-"][..],
            &["--to"],
            &["-o", "a", "-o", "b"],
            &["--bogus"],
            &["no/such/file"],
            // The picture of shop.svg would overwrite its source.
            &[file],
        ] {
            let out = run(args, SOURCE);
            assert_eq!(out.status.code(), Some(2), "{args:?}");
            assert_eq!(text(&out.stdout), "", "{args:?}");
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), SOURCE);
    }

    #[test]
    fn to_mermaid_writes_a_flowchart_beside_the_source() {
        let dir = scratch("draw_mermaid_beside");
        let path = dir.join("shop.horse");
        std::fs::write(&path, SOURCE).unwrap();
        let out = run(&["--to", "mermaid", path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let mmd = dir.join("shop.mmd");
        assert_eq!(
            text(&out.stderr),
            format!("horsegirl draw: wrote {}\n", mmd.display())
        );
        assert_eq!(
            std::fs::read_to_string(mmd).unwrap(),
            "flowchart LR\n  n1[\"Web app\"]\n  n2[\"API gateway\"]\n  n3[\"Orders\"]\n  n1 --> n2\n  n2 --> n3\n"
        );
    }

    #[test]
    fn to_mermaid_warns_for_a_rule_and_a_fact_on_their_lines() {
        let source = "A -> B\nA -x C\nB { owner: Web }\n";
        let out = run(&["--to", "mermaid", "--json"], source);
        assert_eq!(out.status.code(), Some(0));
        assert!(text(&out.stdout).starts_with("flowchart LR\n"));
        let lines: Vec<String> = text(&out.stderr).lines().map(str::to_owned).collect();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].contains("\"code\":\"W0602\"") && lines[0].contains("\"line\":2"));
        assert!(lines[1].contains("\"code\":\"W0602\"") && lines[1].contains("\"line\":3"));
    }

    #[test]
    fn to_mermaid_writes_a_sequence_and_a_flow_for_two_show_lines() {
        let dir = scratch("draw_mermaid_two");
        let path = dir.join("shop.horse");
        let source = "story S {\n  Web -> API: call\n}\nshow flow\nshow sequence of S\n";
        std::fs::write(&path, source).unwrap();
        let out = run(&["--to", "mermaid", path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let flow = std::fs::read_to_string(dir.join("shop-flow.mmd")).unwrap();
        assert!(flow.starts_with("flowchart LR\n"), "{flow}");
        let sequence = std::fs::read_to_string(dir.join("shop-sequence.mmd")).unwrap();
        assert_eq!(
            sequence,
            "sequenceDiagram\n  participant n1 as Web\n  participant n2 as API\n  n1->>n2: call\n"
        );
    }

    #[test]
    fn to_mermaid_refuses_a_lens_with_no_mermaid_form_and_a_theme() {
        let out = run(&["--to", "mermaid"], "A -> B\nshow matrix\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        assert!(text(&out.stderr).contains("E0601"), "{}", text(&out.stderr));
        let out = run(&["--to", "mermaid", "--theme", "ink"], SOURCE);
        assert_eq!(out.status.code(), Some(2));
        assert!(
            text(&out.stderr).contains("`--theme`"),
            "{}",
            text(&out.stderr)
        );
    }

    #[test]
    fn a_theme_changes_the_style_and_no_shape() {
        let plain = text(&run(&[], SOURCE).stdout);
        // The marker id holds a hash of the style, so it differs by theme.
        let body = |svg: &str| {
            let (id, _) = svg
                .split_once("<marker id=\"")
                .unwrap()
                .1
                .split_once('"')
                .unwrap();
            svg[svg.find("</style>").unwrap()..].replace(id, "hg-head")
        };
        for theme in ["plain", "rosette", "blueprint", "ink"] {
            let out = run(&["--theme", theme], SOURCE);
            assert_eq!(out.status.code(), Some(0), "{theme}");
            let svg = text(&out.stdout);
            is_svg(&svg);
            assert_eq!(body(&svg), body(&plain), "{theme}");
        }
        let rosette = text(&run(&["--theme", "rosette"], SOURCE).stdout);
        assert!(rosette.contains("--hg-accent,light-dark(#C92C6D,#EA6FA3)"));
        let ink = text(&run(&["--theme", "ink"], SOURCE).stdout);
        assert!(ink.contains("--hg-accent,light-dark(#000000,#FFFFFF)"));
    }

    #[test]
    fn a_theme_file_sets_the_tokens_it_names() {
        let dir = scratch("draw_theme_file");
        let theme = dir.join("brand.json");
        std::fs::write(
            &theme,
            r##"{"accent": ["#AA0000", "#FF8080"], "font": "Georgia, serif"}"##,
        )
        .unwrap();
        let out = run(&["--theme", theme.to_str().unwrap()], SOURCE);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let svg = text(&out.stdout);
        assert!(svg.contains("--hg-accent,light-dark(#AA0000,#FF8080)"));
        assert!(svg.contains("--hg-ink,light-dark(#1F2328,#E6E8EB)"));
        assert!(svg.contains("font-family:var(--hg-font,Georgia, serif)"));
    }

    #[test]
    fn an_unknown_theme_exits_2_and_names_the_themes() {
        let out = run(&["--theme", "neon"], SOURCE);
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(text(&out.stdout), "");
        let stderr = text(&out.stderr);
        assert!(stderr.contains("`neon` is not a theme"), "{stderr}");
        assert!(
            stderr.contains("plain, rosette, blueprint, ink"),
            "{stderr}"
        );
    }
}

mod theme {
    use super::{scratch, text};
    use std::process::Output;

    fn run(args: &[&str]) -> Output {
        super::run(&[&["theme"], args].concat(), "")
    }

    #[test]
    fn every_shipped_theme_passes() {
        for theme in ["plain", "rosette", "blueprint", "ink"] {
            let out = run(&["check", theme]);
            assert_eq!(out.status.code(), Some(0), "{theme}: {}", text(&out.stdout));
            assert_eq!(
                text(&out.stdout),
                format!("{theme}: 36 measures, 0 failed\n")
            );
        }
    }

    #[test]
    fn grey_ink_on_white_paper_fails_at_4_48_to_1() {
        let dir = scratch("theme_grey");
        let path = dir.join("grey.json");
        std::fs::write(&path, r##"{"ink": ["#777777", "#E6E8EB"]}"##).unwrap();
        let file = path.to_str().unwrap();
        let out = run(&["check", file]);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        assert!(
            stdout.starts_with(&format!(
                "{file}: light: ink #777777 on paper #FFFFFF is 4.48:1. Text needs 4.5:1."
            )),
            "{stdout}"
        );
        assert!(
            stdout.ends_with(&format!("\n{file}: 36 measures, 5 failed\n")),
            "{stdout}"
        );
    }

    #[test]
    fn a_theme_file_that_cannot_be_read_as_one_exits_2() {
        let dir = scratch("theme_bad");
        for (name, body, says) in [
            (
                "token.json",
                r##"{"inc": ["#000000", "#FFFFFF"]}"##,
                "`inc` is not a token",
            ),
            (
                "colour.json",
                r##"{"ink": ["black", "#FFFFFF"]}"##,
                "`black` is not a colour",
            ),
            (
                "pair.json",
                r##"{"ink": "#000000"}"##,
                "`ink` must be two colours",
            ),
            (
                "font.json",
                r#"{"font": "x}</style>"}"#,
                "is not a font stack",
            ),
            ("list.json", "[1]", "one JSON object"),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, body).unwrap();
            let out = run(&["check", path.to_str().unwrap()]);
            assert_eq!(out.status.code(), Some(2), "{name}");
            assert!(
                text(&out.stderr).contains(says),
                "{name}: {}",
                text(&out.stderr)
            );
        }
    }

    #[test]
    fn a_usage_mistake_exits_2() {
        for args in [
            &[][..],
            &["check"],
            &["lint", "plain"],
            &["check", "plain", "ink"],
        ] {
            let out = run(args);
            assert_eq!(out.status.code(), Some(2), "{args:?}");
            assert_eq!(text(&out.stdout), "", "{args:?}");
        }
    }
}

const CHECKOUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/checkout.horse");

/// The output of `horsegirl describe` with `args` on the reference file is
/// the committed snapshot `name`. `HORSEGIRL_BLESS=1` writes it.
fn describe_matches(args: &[&str], name: &str) {
    snapshot_matches(&[&["describe"], args].concat(), name);
}

/// The output of `horsegirl` with `args` and then the reference file is the
/// committed snapshot `name`. `HORSEGIRL_BLESS=1` writes it.
fn snapshot_matches(args: &[&str], name: &str) {
    let out = horsegirl()
        .args(args)
        .arg(CHECKOUT)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let got = text(&out.stdout);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        std::fs::write(&path, &got).expect("the snapshot is written");
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        got == want,
        "{name} moved; read the diff, then run HORSEGIRL_BLESS=1 cargo test -p horsegirl --test cli. It is now:\n{got}"
    );
}

#[test]
fn query_reaches_lists_each_path_from_a_thing_no_link_reaches() {
    snapshot_matches(&["query", "reaches Postgres"], "checkout.query-reaches.txt");
}

#[test]
fn query_owners_lists_the_owners_of_a_story_in_step_order() {
    snapshot_matches(
        &["query", "owners of checkout"],
        "checkout.query-owners.txt",
    );
}

#[test]
fn query_names_the_four_forms_for_a_text_that_is_no_question() {
    for question in [
        "foo",
        "paths Web app",
        "owners checkout",
        "reaches \"Web app",
    ] {
        let out = run(&["query", question, CHECKOUT], "");
        assert_eq!(out.status.code(), Some(2), "{question}");
        assert_eq!(text(&out.stdout), "", "{question}");
        let error = text(&out.stderr);
        assert!(error.contains(horsegirl_core::query::FORMS), "{error}");
    }
}

#[test]
fn query_help_states_the_four_forms() {
    let out = run(&["query", "--help"], "");
    assert!(text(&out.stdout).contains(horsegirl_core::query::FORMS));
}

#[test]
fn query_exits_2_for_a_name_that_is_no_thing_and_names_the_closest() {
    let out = run(&["query", "from Postgress", CHECKOUT], "");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        text(&out.stderr),
        "horsegirl query: No thing is named Postgress. Did you mean Postgres?\n"
    );
}

#[test]
fn query_gives_no_answer_for_a_file_with_an_error() {
    let out = run(&["query", "from A"], "A -> B\nshow flwo\n");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "");
    assert!(text(&out.stderr).contains("so it gives no answer"));
}

#[test]
fn query_reads_standard_input() {
    let out = run(&["query", "paths A to C", "-"], "A -> B\nB -> C\nA -x C\n");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), "A -> B -> C\n");
}

#[test]
fn describe_reads_the_reference_file_back_as_its_snapshot() {
    describe_matches(&[], "checkout.describe.txt");
}

#[test]
fn describe_json_reads_the_reference_file_back_as_its_snapshot() {
    describe_matches(&["--json"], "checkout.describe.json");
}

#[test]
fn describe_prints_the_desc_of_the_picture_that_draw_writes() {
    let source = "A -> B: go & back\nB -> C\n";
    let svg = text(&run(&["draw"], source).stdout);
    let described = text(&run(&["describe"], source).stdout);
    let desc = described
        .trim_end()
        .replace('&', "&amp;")
        .replace('>', "&gt;");
    assert!(svg.contains(&format!("<desc>{desc}</desc>")), "{svg}");
}

#[test]
fn describe_heads_each_picture_of_several_show_lines_with_its_lens() {
    let out = run(&["describe"], "A -> B\nshow flow\nshow flow\n");
    assert_eq!(out.status.code(), Some(0));
    let got = text(&out.stdout);
    assert!(got.starts_with("flow:\n2 things"), "{got}");
    assert!(got.contains("\n\nflow-2:\n2 things"), "{got}");
    let json = text(&run(&["describe", "--json"], "A -> B\nshow flow\nshow flow\n").stdout);
    let lines: Vec<&str> = json.lines().collect();
    assert_eq!(lines.len(), 2, "{json}");
    assert!(
        lines[0].starts_with("{\"picture\":\"flow\",\"things\":2,"),
        "{json}"
    );
    assert!(
        lines[1].starts_with("{\"picture\":\"flow-2\",\"things\":2,"),
        "{json}"
    );
}

// The read-back of a sequence names its story, its columns and its replies,
// as text and as a `story` object in the JSON.
#[test]
fn describe_reads_a_sequence_back_as_its_story() {
    let source = "story s {\n  A -> B: ask\n  B -> A: answer\n}\nshow sequence of s\n";
    let out = run(&["describe"], source);
    assert_eq!(out.status.code(), Some(0));
    let got = text(&out.stdout);
    assert!(
        got.starts_with(
            "Sequence of s: 2 steps between 2 things.\nColumns: A, B.\n1 reply and 1 activation bar.\n"
        ),
        "{got}"
    );
    let json = text(&run(&["describe", "--json"], source).stdout);
    assert!(
        json.contains(r#""story":{"name":"s","steps":2,"replies":1,"columns":["A","B"]"#),
        "{json}"
    );
}

// A sequence with no step is an error, so no empty picture is read back.
#[test]
fn describe_gives_no_read_back_of_a_sequence_with_no_step() {
    for source in [
        "A -> B\nstory s {\n}\nshow sequence of s\n",
        "A { owner: x }\nB { owner: y }\nstory s {\n  A -> B\n}\nshow sequence of s where owner is y\n",
    ] {
        let out = run(&["describe"], source);
        assert_eq!(out.status.code(), Some(1), "{source}");
        assert_eq!(text(&out.stdout), "", "{source}");
        let out = run(&["draw"], source);
        assert_eq!(out.status.code(), Some(1), "{source}");
    }
}

#[test]
fn describe_gives_no_read_back_of_a_file_with_an_error() {
    let out = run(&["describe"], "A -> \n");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "");
    let stderr = text(&out.stderr);
    assert!(stderr.contains("so no picture was drawn"), "{stderr}");
    let out = run(&["describe", "--json"], "A -> \n");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "");
}

mod add {
    use super::*;

    const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

    /// A file of its own in a scratch directory.
    fn file(test: &str, content: &str) -> String {
        let path = scratch(test).join("f.horse");
        std::fs::write(&path, content).expect("the file is written");
        path.display().to_string()
    }

    #[test]
    fn a_link_that_is_there_changes_nothing_and_names_its_line() {
        let path = file("add_duplicate", CHECKOUT);
        let out = run(&["add", &path, "Orders -> Postgres"], "");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), CHECKOUT);
        assert_eq!(
            text(&out.stdout),
            format!("{path}:17: already there: Orders -> Postgres\n")
        );
    }

    #[test]
    fn a_chain_appends_one_link_per_line() {
        let path = file("add_chain", "X -> Y");
        let out = run(&["add", &path, "A -> B -> C"], "");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "X -> Y\nA -> B\nB -> C\n"
        );
        assert_eq!(
            text(&out.stdout),
            format!("{path}:2: added A -> B\n{path}:3: added B -> C\n")
        );
    }

    #[test]
    fn a_key_with_another_value_exits_1_and_changes_nothing() {
        let path = file("add_conflict", CHECKOUT);
        let out = run(&["add", &path, "API gateway { owner: X }"], "");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), CHECKOUT);
        assert!(text(&out.stderr).contains("owner: Platform"));
    }

    #[test]
    fn a_file_with_an_error_exits_1_and_changes_nothing() {
        let path = file("add_error", "A -> -> B\n");
        let out = run(&["add", &path, "C -> D"], "");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "A -> -> B\n");
        assert!(text(&out.stderr).contains("error[E0006]"));
    }

    #[test]
    fn a_usage_mistake_exits_2() {
        let path = file("add_usage", "A -> B\n");
        for args in [
            &["add"][..],
            &["add", &path],
            &["add", &path, "C -> D", "extra"],
            &["add", "no/such/file", "C -> D"],
        ] {
            let out = run(args, "");
            assert_eq!(out.status.code(), Some(2), "{args:?}");
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "A -> B\n");
    }
}

/// Runs `suggest` on `args` and `input`, and returns what it printed.
fn suggested(args: &[&str], input: &str) -> String {
    let out = run(&[&["suggest"], args].concat(), input);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    text(&out.stdout)
}

#[test]
fn suggest_reads_the_reference_file_as_its_snapshot() {
    let got = suggested(&[], include_str!("../../../examples/checkout.horse"));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/checkout.suggest.txt");
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        std::fs::write(&path, &got).expect("the snapshot is written");
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        got == want,
        "checkout.suggest.txt moved; read the diff, then run HORSEGIRL_BLESS=1 cargo test -p horsegirl --test cli. It is now:\n{got}"
    );
    assert!(got.contains("flow: drawn."), "{got}");
    assert!(got.contains("matrix: drawn."), "{got}");
}

#[test]
fn suggest_says_a_file_with_no_story_needs_one_for_sequence_and_lanes() {
    let got = suggested(&[], "A -> B\n");
    for lens in ["sequence", "lanes"] {
        let line = got
            .lines()
            .find(|line| line.starts_with(&format!("{lens}: ")))
            .unwrap_or_default();
        assert!(line.contains("needs a story"), "{got}");
        assert!(line.contains("story <name> { ... }"), "{got}");
    }
}

// Both owners are stated on groups, and `check` draws `show seams` for them.
#[test]
fn suggest_reads_the_owner_that_a_part_takes_from_its_group() {
    let got = suggested(
        &[],
        "Ward { owner: Nursing }\nDesk { owner: Front }\nWard { Nurse }\nDesk { Phone }\nNurse -> Phone\n",
    );
    assert!(got.contains("seams: drawn"), "{got}");
}

#[test]
fn suggest_names_the_link_that_flow_lacks() {
    let got = suggested(&[], "A, B\n");
    assert!(got.contains("flow: needs a link."), "{got}");
}

#[test]
fn suggest_json_gives_one_object_for_each_lens() {
    let got = suggested(&["--json"], "A -> B\n");
    assert_eq!(got.lines().count(), 8, "{got}");
    assert_eq!(
        got.lines().nth(1),
        Some(
            "{\"lens\":\"sequence\",\"state\":\"missing\",\"missing\":[\"story\"],\"question\":\"Who calls whom, in what order.\"}"
        )
    );
}

#[test]
fn the_reference_page_shows_what_suggest_prints_for_its_example() {
    let got = suggested(
        &[],
        include_str!("../../horsegirl-core/tests/golden/suggest.horse"),
    );
    let page = include_str!("../../../docs/reference.md");
    assert!(
        page.contains(&format!("$ horsegirl suggest shop.horse\n{got}```")),
        "docs/reference.md does not show this output of `suggest`:\n{got}"
    );
}

mod convert {
    use super::{scratch, text};
    use std::path::{Path, PathBuf};
    use std::process::Output;

    use horsegirl_core::check::check;
    use horsegirl_core::diagnostic::Severity;
    use horsegirl_core::model::lower;
    use horsegirl_core::syntax::parse;

    fn run(args: &[&str], input: &str) -> Output {
        super::run(&[&["convert"], args].concat(), input)
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The flowcharts of the corpus, in the same order on every machine.
    fn flowcharts() -> Vec<PathBuf> {
        let dir = root().join("corpus/flowcharts");
        let mut paths: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "mmd"))
            .collect();
        paths.sort();
        paths
    }

    #[test]
    fn the_corpus_is_what_convert_writes() {
        let paths = flowcharts();
        assert_eq!(paths.len(), 239);
        let bless = std::env::var_os("HORSEGIRL_BLESS").is_some();
        let mut stale = Vec::new();
        let mut notes = 0;
        for path in &paths {
            let out = run(&[path.to_str().unwrap()], "");
            assert_eq!(out.status.code(), Some(0), "{}", path.display());
            let horse = text(&out.stdout);
            let errors: Vec<_> = check(&horse)
                .into_iter()
                .filter(|d| d.severity() == Severity::Error)
                .collect();
            assert!(errors.is_empty(), "{}: {errors:?}", path.display());
            // A fact written with the wrong quotes would not parse as one note.
            for thing in lower(&parse(&horse).tree).things {
                let own: Vec<_> = thing.facts.iter().filter(|f| f.key == "note").collect();
                assert!(own.len() <= 1, "{}: {}", path.display(), thing.name);
                notes += own.len();
            }
            let stem = path.file_stem().unwrap().to_str().unwrap();
            let written = root().join(format!("corpus/horse/{stem}.horse"));
            if bless {
                std::fs::write(&written, &horse).unwrap();
            } else if std::fs::read_to_string(&written).ok().as_deref() != Some(&horse) {
                stale.push(stem.to_owned());
            }
        }
        // SPIKE-17 counts 169 names with a line break that need quotes. The
        // 686 notes are all the labels with a second line that holds text.
        assert_eq!(notes, 686);
        assert!(
            stale.is_empty(),
            "corpus/horse differs from convert for {stale:?}; run HORSEGIRL_BLESS=1 cargo test -p horsegirl --test cli and commit the files"
        );
    }

    #[test]
    fn a_pie_chart_exits_1_and_names_what_convert_reads() {
        let out = run(&["--from", "mermaid"], "pie title Pets\n  \"Dogs\" : 3\n");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        let error = text(&out.stderr);
        assert!(error.contains("error[E0600]"), "{error}");
        for word in ["`pie`", "`flowchart`", "`graph`", "`sequenceDiagram`"] {
            assert!(error.contains(word), "{word}: {error}");
        }
    }

    #[test]
    fn an_untitled_sequence_diagram_names_its_story_after_the_file() {
        let dir = scratch("convert_sequence");
        let path = dir.join("sign in.mmd");
        std::fs::write(&path, "sequenceDiagram\nA->>B: hi\n").unwrap();
        let out = run(&[path.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0));
        let story = "A\nB\n\nstory sign in {\n  A -> B: hi\n}\n\nshow sequence of sign in\n";
        assert_eq!(text(&out.stdout), story);
        let out = run(&["--from", "mermaid"], "sequenceDiagram\nA->>B: hi\n");
        assert_eq!(out.status.code(), Some(0));
        assert!(text(&out.stdout).ends_with("show sequence of Sequence\n"));
    }

    // The help of draw says this, so the help and the reference change with
    // this pin.
    #[test]
    fn draw_draws_a_sequence_diagram_as_svg_and_as_mermaid() {
        let path = root().join("corpus/sequence/0001.mmd");
        let path = path.to_str().unwrap();
        let out = super::run(&["draw", path, "-o", "-"], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let picture = text(&out.stdout);
        assert!(
            picture.starts_with("<svg") && picture.contains("class=\"lifeline"),
            "{picture}"
        );
        let out = super::run(&["draw", "--to", "mermaid", path, "-o", "-"], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let picture = text(&out.stdout);
        assert!(
            picture.starts_with("sequenceDiagram\n") && picture.contains("n1->>n2: service URL"),
            "{picture}"
        );
    }

    #[test]
    fn a_warning_names_the_line_and_exits_0() {
        let out = run(&["--from", "mermaid"], "graph TD\nA --> B\nA --x C\n");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "A -> B\nA -> C\n");
        assert!(text(&out.stderr).contains("warning[W0601]"));
        assert!(
            text(&out.stderr).contains("<stdin>:3:3"),
            "{}",
            text(&out.stderr)
        );
        let json = run(&["--from", "mermaid", "--json"], "graph TD\nA --x C\n");
        assert!(text(&json.stderr).starts_with("{\"code\":\"W0601\""));
    }

    #[test]
    fn a_file_is_mermaid_only_by_its_extension_or_from() {
        let dir = scratch("convert_extension");
        let mmd = dir.join("shop.mmd");
        let other = dir.join("shop.txt");
        for path in [&mmd, &other] {
            std::fs::write(path, "graph LR\nA --> B\n").unwrap();
        }
        let out = run(&[mmd.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "A -> B\n");
        let out = run(&[other.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(2));
        assert!(text(&out.stderr).contains("--from mermaid"));
        let out = run(&["--from", "mermaid", other.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0));
        let out = run(&["--from", "dot"], "");
        assert_eq!(out.status.code(), Some(2));
    }

    #[test]
    fn o_writes_the_file() {
        let dir = scratch("convert_o");
        let out_path = dir.join("shop.horse");
        let out = run(
            &["--from", "mermaid", "-o", out_path.to_str().unwrap()],
            "graph LR\nA --> B\n",
        );
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(text(&out.stdout), "");
        assert_eq!(std::fs::read_to_string(out_path).unwrap(), "A -> B\n");
    }

    #[test]
    fn o_never_overwrites_the_input_by_another_spelling() {
        let dir = scratch("convert_o_input");
        let source = "graph LR\nA --> B\n";
        std::fs::write(dir.join("ow.mmd"), source).unwrap();
        for command in ["convert", "draw"] {
            let out = super::horsegirl()
                .args([command, "ow.mmd", "-o", "./ow.mmd"])
                .current_dir(&dir)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(2), "{command}");
            let error = text(&out.stderr);
            assert!(error.contains("would overwrite"), "{command}: {error}");
            assert_eq!(std::fs::read_to_string(dir.join("ow.mmd")).unwrap(), source);
        }
    }

    #[cfg(unix)]
    #[test]
    fn o_never_overwrites_the_input_through_a_hard_link() {
        let dir = scratch("convert_o_hard_link");
        let source = "graph LR\nA --> B\n";
        std::fs::write(dir.join("hl.mmd"), source).unwrap();
        let _ = std::fs::remove_file(dir.join("hl2.mmd"));
        std::fs::hard_link(dir.join("hl.mmd"), dir.join("hl2.mmd")).unwrap();
        for command in ["convert", "draw"] {
            let out = super::horsegirl()
                .args([command, "hl.mmd", "-o", "hl2.mmd"])
                .current_dir(&dir)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(2), "{command}");
            let error = text(&out.stderr);
            assert!(error.contains("would overwrite"), "{command}: {error}");
            assert_eq!(std::fs::read_to_string(dir.join("hl.mmd")).unwrap(), source);
        }
    }

    #[test]
    fn draw_reads_a_mermaid_file_by_its_extension() {
        let dir = scratch("convert_draw");
        let mmd = dir.join("shop.mmd");
        std::fs::write(&mmd, "graph LR\nA[Web app] --> B[Orders]\n").unwrap();
        let out = super::run(&["draw", mmd.to_str().unwrap()], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let picture = std::fs::read_to_string(dir.join("shop.svg")).unwrap();
        assert!(picture.contains(">Web app<"), "{picture}");
        // draw reads standard input as horsegirl, even when the text is
        // Mermaid: read as Mermaid, `A -> B` would give W0600.
        let out = super::run(&["draw", "-o", "-"], "graph TD\nA -> B\n");
        assert_eq!(out.status.code(), Some(0));
        let error = text(&out.stderr);
        assert!(error.contains("N0101"), "{error}");
        assert!(!error.contains("W0600"), "{error}");
    }
}

#[test]
fn draw_to_text_prints_the_flow_down_in_ascii() {
    snapshot_matches(&["draw", "--to", "text", "-o", "-"], "checkout.txt");
}

#[test]
fn draw_to_text_with_boxes_prints_box_drawing_characters() {
    snapshot_matches(
        &["draw", "--to", "text", "--chars", "boxes", "-o", "-"],
        "checkout.boxes.txt",
    );
}

#[test]
fn draw_to_text_wider_than_its_limit_gives_e0306_and_no_picture() {
    let out = horsegirl()
        .args(["draw", "--to", "text", "--width", "30", "-o", "-", CHECKOUT])
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "{}", text(&out.stdout));
    let stderr = text(&out.stderr);
    assert!(
        stderr.contains("E0306") && stderr.contains("columns wide, and the limit is 30"),
        "{stderr}"
    );
}

#[test]
fn draw_to_text_writes_a_txt_file_beside_the_input() {
    let dir = scratch("draw_to_text_writes_a_txt_file_beside_the_input");
    let path = dir.join("shop.horse");
    std::fs::write(&path, "A -> B: go\n").unwrap();
    let out = horsegirl()
        .args(["draw", "--to", "text"])
        .arg(&path)
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let picture = std::fs::read_to_string(dir.join("shop.txt")).unwrap();
    assert!(
        picture.contains("| A |") && picture.contains("go"),
        "{picture}"
    );
}

#[test]
fn draw_names_a_text_option_without_to_text_and_a_bad_value() {
    for (args, want) in [
        (
            &["--width", "80"][..],
            "`--width` sets a text picture; add `--to text`",
        ),
        (&["--chars", "boxes"][..], "`--chars` sets a text picture"),
        (
            &["--to", "text", "--width", "0"][..],
            "`--width 0` is not a number",
        ),
        (
            &["--to", "text", "--chars", "fancy"][..],
            "the sets are ascii and boxes",
        ),
        (
            &["--to", "text", "--theme", "ink"][..],
            "a text picture has no colour",
        ),
        (
            &["--to", "png"][..],
            "the formats are svg, mermaid and text",
        ),
    ] {
        let out = run(&[&["draw"], args].concat(), "A -> B\n");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.contains(want), "{args:?}: {stderr}");
    }
}

mod verify {
    use super::{horsegirl, scratch, text};
    use std::path::Path;

    const SHOP: &str = "Orders -> Postgres: save  @ src/repo.rs:2\n";

    /// A repository in its own folder: a `.git` folder, `src/repo.rs` and the
    /// file `docs/shop.horse` that holds `horse`.
    fn repository(test: &str, horse: &str) -> std::path::PathBuf {
        let root = scratch(test);
        for dir in [".git", "src", "docs"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(
            root.join("src/repo.rs"),
            "fn save() {\n  postgres.insert(order)\n}\n",
        )
        .unwrap();
        std::fs::write(root.join("docs/shop.horse"), horse).unwrap();
        root
    }

    fn verify(root: &Path, args: &[&str]) -> std::process::Output {
        horsegirl()
            .arg("verify")
            .args(args)
            .arg(root.join("docs/shop.horse"))
            .output()
            .unwrap()
    }

    #[test]
    fn a_citation_that_holds_exits_0() {
        let root = repository("verify-holds", SHOP);
        let out = verify(&root, &[]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
        assert!(text(&out.stdout).ends_with(": 0 errors, 0 warnings, 0 notes\n"));
    }

    #[test]
    fn a_moved_file_exits_1_and_names_the_old_path() {
        let root = repository("verify-moved", SHOP);
        std::fs::create_dir_all(root.join("src/store")).unwrap();
        std::fs::rename(root.join("src/repo.rs"), root.join("src/store/repo.rs")).unwrap();
        let out = verify(&root, &["--json"]);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        assert_eq!(stdout.lines().count(), 1, "{stdout}");
        assert!(stdout.starts_with("{\"code\":\"E0700\""), "{stdout}");
        assert!(stdout.contains("cites `src/repo.rs`"), "{stdout}");
    }

    #[test]
    fn root_names_the_folder_that_paths_are_read_from() {
        let root = repository("verify-root", "Orders -> Postgres  @ repo.rs:2\n");
        let src = root.join("src");
        let out = verify(&root, &["--root", src.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
        let out = verify(&root, &[]);
        assert_eq!(out.status.code(), Some(1));
        assert!(text(&out.stdout).contains("error[E0700]"));
    }

    #[test]
    fn a_path_outside_the_root_is_not_read() {
        let root = repository(
            "verify-outside",
            "A -> B  @ ../outside.txt:1\nA -> C  @ /etc/hostname:1\n",
        );
        let out = verify(&root, &["--json"]);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        let codes: Vec<&str> = stdout.lines().map(|line| &line[9..14]).collect();
        assert_eq!(codes, ["E0701", "E0701"], "{stdout}");
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_out_of_the_root_is_not_read() {
        let root = repository("verify-symlink", "A -> secret  @ src/link.rs:1\n");
        let outside = root.with_file_name("verify-symlink-outside.txt");
        std::fs::write(&outside, "A secret\n").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("src/link.rs")).unwrap();
        let out = verify(&root, &["--json"]);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        assert!(stdout.starts_with("{\"code\":\"E0701\""), "{stdout}");
    }

    #[test]
    fn an_error_of_check_comes_first_and_exits_1() {
        let root = repository(
            "verify-check",
            "Orders -> Postgres -> Bank @ src/repo.rs:2\n",
        );
        let out = verify(&root, &["--json"]);
        assert_eq!(out.status.code(), Some(1));
        assert!(text(&out.stdout).starts_with("{\"code\":\"E0010\""));
    }

    /// Runs verify in the folder `dir` with `args`, and `input` on standard
    /// input, and stops it after ten seconds: a run that hangs fails.
    fn verify_in(dir: &Path, args: &[&str], input: &str) -> std::process::Output {
        use std::io::Write as _;
        let mut child = horsegirl()
            .arg("verify")
            .args(args)
            .current_dir(dir)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let start = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > std::time::Duration::from_secs(10) {
                child.kill().unwrap();
                panic!("verify did not end in ten seconds");
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        child.wait_with_output().unwrap()
    }

    #[test]
    fn the_root_is_found_from_a_relative_file_and_from_standard_input() {
        let root = repository("verify-relative", SHOP);
        let docs = root.join("docs");
        for (dir, args) in [
            (&docs, &["shop.horse"][..]),
            (&root, &["docs/shop.horse"][..]),
        ] {
            let out = verify_in(dir, args, "");
            assert_eq!(
                out.status.code(),
                Some(0),
                "{args:?}: {}",
                text(&out.stdout)
            );
        }
        let out = verify_in(&docs, &[], SHOP);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
        assert_eq!(
            text(&out.stdout),
            "<stdin>: 0 errors, 0 warnings, 0 notes\n"
        );
        let out = verify_in(&docs, &[], "Orders -> Postgres  @ src/gone.rs:1\n");
        assert_eq!(out.status.code(), Some(1));
    }

    #[cfg(unix)]
    #[test]
    fn a_fifo_is_not_read_and_does_not_hang() {
        let root = repository("verify-fifo", "A -> B  @ src/pipe:1\n");
        let made = std::process::Command::new("mkfifo")
            .arg(root.join("src/pipe"))
            .status()
            .unwrap();
        assert!(made.success());
        let out = verify_in(&root, &["--json", "docs/shop.horse"], "");
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        assert!(stdout.starts_with("{\"code\":\"E0700\""), "{stdout}");
        assert!(stdout.contains("it is not a file"), "{stdout}");
    }

    #[test]
    fn a_file_over_8_mib_is_not_read() {
        let root = repository("verify-large", "A -> B  @ src/big.txt:1\n");
        // A sparse file: its size counts, and it takes no room on the disk.
        let big = std::fs::File::create(root.join("src/big.txt")).unwrap();
        big.set_len(8 * 1024 * 1024 + 1).unwrap();
        let out = verify(&root, &["--json"]);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        assert!(stdout.contains("larger than 8 MiB"), "{stdout}");
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_link_out_of_the_root_is_outside_and_not_gone() {
        let root = repository(
            "verify-dangling",
            "A -> B  @ src/link.rs:1\nA -> C  @ lib/gone.rs:1\n",
        );
        let target = root.with_file_name("verify-dangling-nothing.txt");
        let _ = std::fs::remove_file(&target);
        std::os::unix::fs::symlink(&target, root.join("src/link.rs")).unwrap();
        // A folder link out of the root, with no file under it.
        std::os::unix::fs::symlink(root.parent().unwrap(), root.join("lib")).unwrap();
        let out = verify(&root, &["--json"]);
        let stdout = text(&out.stdout);
        let codes: Vec<&str> = stdout.lines().map(|line| &line[9..14]).collect();
        assert_eq!(codes, ["E0701", "E0701"], "{stdout}");
    }

    /// The codes that verify gives for each line of `horse`, in a repository
    /// that holds `links`: each a path from the root and its target.
    #[cfg(unix)]
    fn codes_with_links(test: &str, horse: &str, links: &[(&str, &str)]) -> Vec<String> {
        let root = repository(test, horse);
        for (link, target) in links {
            let at = root.join(link);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(target, at).unwrap();
        }
        let out = verify(&root, &["--json"]);
        let stdout = text(&out.stdout);
        stdout.lines().map(|line| line[9..14].to_owned()).collect()
    }

    #[cfg(unix)]
    #[test]
    fn a_chain_of_links_that_ends_out_of_the_root_is_outside() {
        let codes = codes_with_links(
            "verify-chain",
            "A -> B  @ l_chain:1\n",
            &[("l_chain", "l_dang"), ("l_dang", "/nowhere-horsegirl/nope")],
        );
        assert_eq!(codes, ["E0701"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_dotdot_in_a_link_target_is_read_from_the_real_folder() {
        // `d/e/up` is the root, so `d/e/up/l2` leads to the folder above it.
        let codes = codes_with_links(
            "verify-up",
            "A -> B  @ d/e/up/l2:1\n",
            &[("d/e/up", "../.."), ("l2", "../gone")],
        );
        assert_eq!(codes, ["E0701"]);
        // `a/l` is `x/y/z/l`, and `../../gone` from there is `x/gone`: inside.
        let codes = codes_with_links(
            "verify-down",
            "A -> B  @ a/l:1\n",
            &[("a", "x/y/z"), ("x/y/z/l", "../../gone")],
        );
        assert_eq!(codes, ["E0700"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_through_another_name_of_the_root_to_a_gone_file_is_gone() {
        // `alias` is a second name of the scratch folder that holds the
        // root, as `/tmp` is of `/private/tmp` on macOS.
        let root = repository("verify-alias", "A -> B  @ src/l:1\n");
        let alias = root.with_file_name("verify-alias-name");
        let _ = std::fs::remove_file(&alias);
        std::os::unix::fs::symlink(&root, &alias).unwrap();
        std::os::unix::fs::symlink(alias.join("src/gone.rs"), root.join("src/l")).unwrap();
        let out = verify(&root, &["--json"]);
        let stdout = text(&out.stdout);
        assert!(stdout.starts_with("{\"code\":\"E0700\""), "{stdout}");
    }

    #[cfg(unix)]
    #[test]
    fn links_that_go_round_are_not_read() {
        let codes = codes_with_links(
            "verify-loop",
            "A -> B  @ one:1\n",
            &[("one", "two"), ("two", "one")],
        );
        assert_eq!(codes, ["E0700"]);
    }

    #[test]
    fn a_root_that_is_a_file_exits_2() {
        let root = repository("verify-root-file", SHOP);
        let file = root.join("src/repo.rs");
        let out = verify(&root, &["--root", file.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(2));
        assert!(text(&out.stderr).contains("is not a folder"));
    }

    #[test]
    fn a_root_that_cannot_be_read_exits_2() {
        let root = repository("verify-no-root", SHOP);
        let out = verify(&root, &["--root", root.join("nowhere").to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(2));
        assert!(text(&out.stderr).contains("cannot read --root"));
    }
}

mod load {
    use super::{horsegirl, scratch, text};
    use std::path::{Path, PathBuf};

    const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
    const CALLS: &str = include_str!("../../../examples/checkout.calls.csv");

    /// A repository in its own folder: a `.git` folder, the reference table
    /// in `data/calls.csv`, and `horse` in `docs/shop.horse`.
    fn repository(test: &str, horse: &str) -> PathBuf {
        let root = scratch(test);
        for dir in [".git", "data", "docs"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("data/calls.csv"), CALLS).unwrap();
        std::fs::write(root.join("docs/shop.horse"), horse).unwrap();
        root
    }

    /// The reference file, with the table loaded and thickness bound.
    fn thick() -> String {
        let body = CHECKOUT.replace("show flow\n", "");
        format!("load data/calls.csv\n{body}show flow {{ thickness: calls }}\n")
    }

    fn command(root: &Path, args: &[&str]) -> std::process::Output {
        horsegirl()
            .args(args)
            .arg(root.join("docs/shop.horse"))
            .output()
            .unwrap()
    }

    /// The `stroke-width` of each link path of `svg`, in order.
    fn widths(svg: &str) -> Vec<String> {
        svg.lines()
            .filter(|line| line.starts_with("<path class=\"link"))
            .map(|line| {
                let at = line.find("stroke-width=\"").map(|at| at + 14);
                at.map_or_else(String::new, |at| {
                    line[at..].split('"').next().unwrap_or_default().to_owned()
                })
            })
            .collect()
    }

    #[test]
    fn thickness_draws_the_reference_file_in_proportion_to_the_data() {
        let root = repository("load-thick", &thick());
        let out = command(&root, &["draw", "-o", "-"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let svg = text(&out.stdout);
        // The links in the order of the model, and the largest, 1200 calls,
        // is 6 px wide: 600 calls is 3 px and 300 is 1.5 px.
        assert_eq!(
            widths(&svg),
            ["6", "3", "1.5", "6", "4.5", "6", "4.5", "4.5", "3"],
            "{svg}"
        );
    }

    #[test]
    fn a_row_that_names_no_thing_is_a_warning_with_the_name() {
        let root = repository("load-unnamed", &thick());
        let table = format!("{CALLS}Orders,Shipping,40\n");
        std::fs::write(root.join("data/calls.csv"), table).unwrap();
        let things = root.join("data/teams.csv");
        std::fs::write(things, "name,team\nOrders,Commerce\nLedger,Finance\n").unwrap();
        let horse = format!("load data/teams.csv\n{}", thick());
        std::fs::write(root.join("docs/shop.horse"), horse).unwrap();
        let out = command(&root, &["check", "--json"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
        let stdout = text(&out.stdout);
        let warnings: Vec<&str> = stdout.lines().filter(|l| l.contains("W0800")).collect();
        assert_eq!(warnings.len(), 2, "{stdout}");
        assert!(warnings[0].contains("`Ledger`"), "{stdout}");
        assert!(warnings[1].contains("`Shipping`"), "{stdout}");
    }

    #[test]
    fn load_reads_only_paths_inside_the_root() {
        let root = repository(
            "load-outside",
            "load ../outside.csv\nload /etc/hostname.csv\nA -> B\n",
        );
        std::fs::write(root.with_file_name("outside.csv"), "name,n\nA,1\n").unwrap();
        let out = command(&root, &["check", "--json"]);
        assert_eq!(out.status.code(), Some(1));
        let stdout = text(&out.stdout);
        let codes: Vec<&str> = stdout.lines().map(|line| &line[9..14]).collect();
        assert_eq!(codes, ["E0801", "E0801"], "{stdout}");
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_out_of_the_root_is_not_loaded() {
        let root = repository("load-symlink", "load data/link.csv\nA -> B\n");
        let outside = root.with_file_name("load-symlink-outside.csv");
        std::fs::write(&outside, "name,n\nA,1\n").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("data/link.csv")).unwrap();
        let out = command(&root, &["draw", "-o", "-"]);
        assert_eq!(out.status.code(), Some(1));
        assert!(
            text(&out.stderr).contains("error[E0801]"),
            "{}",
            text(&out.stderr)
        );
    }

    #[test]
    fn root_names_the_folder_that_a_table_is_read_from() {
        let root = repository("load-root", "load calls.csv\nA -> B\n");
        let data = root.join("data");
        let out = command(&root, &["check", "--root", data.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
        let out = command(&root, &["check"]);
        assert_eq!(out.status.code(), Some(1));
        assert!(text(&out.stdout).contains("error[E0800]"));
    }

    #[test]
    fn every_command_that_checks_reads_the_tables() {
        let horse = "load data/tier.csv\nA -> B\nB -> C\nshow flow where tier is gold\nshow flow { thickness: calls }\n";
        let root = repository("load-agree", horse);
        std::fs::write(root.join("data/tier.csv"), "name,tier\nA,gold\nB,gold\n").unwrap();
        let file = root.join("docs/shop.horse");
        let check = command(&root, &["check"]);
        assert_eq!(check.status.code(), Some(0), "{}", text(&check.stdout));
        assert!(text(&check.stdout).ends_with(": 0 errors, 1 warning, 0 notes\n"));
        let fix = command(&root, &["fix"]);
        assert_eq!(fix.status.code(), Some(0), "{}", text(&fix.stderr));
        let stderr = text(&fix.stderr);
        assert!(stderr.contains("warning[W0801]"), "{stderr}");
        assert!(
            stderr.ends_with("left: 0 errors, 1 warning, 0 notes\n"),
            "{stderr}"
        );
        let verify = command(&root, &["verify"]);
        assert_eq!(verify.status.code(), Some(0), "{}", text(&verify.stdout));
        let query = horsegirl()
            .args(["query", "paths A to C"])
            .arg(&file)
            .output()
            .unwrap();
        assert_eq!(query.status.code(), Some(0), "{}", text(&query.stderr));
        assert!(!text(&query.stderr).contains("E0304"));
        let add = horsegirl()
            .arg("add")
            .arg(&file)
            .arg("C -> D")
            .output()
            .unwrap();
        assert_eq!(add.status.code(), Some(0), "{}", text(&add.stderr));
        assert_eq!(
            text(&add.stdout).lines().count(),
            1,
            "{}",
            text(&add.stdout)
        );
    }

    #[test]
    fn query_owners_reads_the_owners_of_a_table() {
        let horse = "load data/owners.csv\nstory S {\n  A -> B\n}\n";
        let root = repository("load-owners", horse);
        std::fs::write(
            root.join("data/owners.csv"),
            "name,owner\nA,Web\nB,Platform\n",
        )
        .unwrap();
        let out = horsegirl()
            .args(["query", "owners of S"])
            .arg(root.join("docs/shop.horse"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let stdout = text(&out.stdout);
        assert!(
            stdout.contains("Web") && stdout.contains("Platform"),
            "{stdout}"
        );
    }
}

mod diff {
    use super::{run, scratch, text};

    const BEFORE: &str = "a -> b\nb -> c\n";
    const AFTER: &str = "a -> b\nb -> d\n";

    /// The paths of files with these texts, in a folder of the test.
    fn files(test: &str, texts: &[&str]) -> Vec<String> {
        let dir = scratch(test);
        let path = |(n, text): (usize, &&str)| {
            let path = dir.join(format!("v{n}.horse"));
            std::fs::write(&path, text).expect("the file is written");
            path.to_str().expect("the path is UTF-8").to_owned()
        };
        texts.iter().enumerate().map(path).collect()
    }

    #[test]
    fn prints_the_picture_of_what_changed() {
        let files = files("diff-prints", &[BEFORE, AFTER]);
        let out = run(&["diff", &files[0], &files[1]], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let svg = text(&out.stdout);
        assert!(svg.starts_with("<svg "));
        assert!(
            svg.contains("Added: d, b -&gt; d.\nRemoved: c, b -&gt; c."),
            "{svg}"
        );
        // Either file can be standard input, and the switches go anywhere.
        let piped = run(&["diff", "-", &files[1]], BEFORE);
        assert_eq!(text(&piped.stdout), svg);
        let read = run(&["diff", &files[0], "--read-back", "-"], AFTER);
        assert!(text(&read.stdout).ends_with("Added: d, b -> d.\nRemoved: c, b -> c.\n"));
        let json = run(&["diff", "--json", "--read-back", &files[0], &files[1]], "");
        let json = text(&json.stdout);
        assert!(json.starts_with("{\"picture\":\"flow\","), "{json}");
        assert!(json.contains("\"changes\":{\"added\":"), "{json}");
    }

    #[test]
    fn of_a_file_with_itself_prints_what_draw_prints() {
        let files = files("diff-same", &[BEFORE]);
        let diff = run(&["diff", &files[0], &files[0]], "");
        let draw = run(&["draw", "-o", "-", &files[0]], "");
        assert_eq!(text(&diff.stdout), text(&draw.stdout));
        let read = run(&["diff", "--read-back", &files[0], &files[0]], "");
        assert!(text(&read.stdout).ends_with("Added: nothing.\nRemoved: nothing.\n"));
        let json = run(&["diff", "--read-back", "--json", &files[0], &files[0]], "");
        let nothing = "{\"things\":[],\"links\":[]}";
        let expected = format!(
            ",\"changes\":{{\"added\":{nothing},\"removed\":{nothing},\
             \"changed\":{nothing},\"stories\":[]}}}}\n"
        );
        assert!(
            text(&json.stdout).ends_with(&expected),
            "{}",
            text(&json.stdout)
        );
    }

    #[test]
    fn writes_one_file_for_each_show_line() {
        let after = format!("{AFTER}show flow\nshow matrix\n");
        let files = files("diff-several", &[BEFORE, &after]);
        let out = run(&["diff", &files[0], &files[1]], "");
        assert_eq!(out.status.code(), Some(2));
        assert!(text(&out.stderr).contains("Name a directory with -o"));
        let dir = scratch("diff-several-out");
        let to = dir.to_str().expect("the path is UTF-8");
        let out = run(&["diff", "-o", to, &files[0], &files[1]], "");
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        for name in ["v1-flow.svg", "v1-matrix.svg"] {
            assert!(dir.join(name).is_file(), "{name}");
        }
    }

    #[test]
    fn overwrites_neither_file() {
        let files = files("diff-overwrite", &[BEFORE, AFTER]);
        for (out, text_was) in files.iter().zip([BEFORE, AFTER]) {
            let done = run(&["diff", "-o", out, &files[0], &files[1]], "");
            assert_eq!(done.status.code(), Some(2));
            assert_eq!(std::fs::read_to_string(out).expect("it is there"), text_was);
        }
    }

    #[test]
    fn names_the_errors_of_both_files_and_draws_nothing() {
        let files = files(
            "diff-errors",
            &["a -> b\nshow flwo\n", "c -> d\nshow matrx\n"],
        );
        let out = run(&["diff", &files[0], &files[1]], "");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(text(&out.stdout), "");
        let errors = text(&out.stderr);
        assert!(
            errors.contains("flwo") && errors.contains("matrx"),
            "{errors}"
        );
        // Each object names its file.
        let out = run(&["diff", "--json", &files[0], &files[1]], "");
        let errors = text(&out.stderr);
        let of = |file: &String| {
            let name = format!(",\"file\":\"{file}\",\"fix\":");
            errors.lines().filter(|line| line.contains(&name)).count()
        };
        assert_eq!([of(&files[0]), of(&files[1])], [1, 1], "{errors}");
    }

    #[test]
    fn exits_2_unless_it_gets_two_files() {
        let files = files("diff-usage", &[BEFORE]);
        let one = files[0].as_str();
        for args in [
            &["diff"][..],
            &["diff", one],
            &["diff", "-", "-"],
            &["diff", one, one, one],
            &["diff", one, "none.horse"],
            &["diff", "none.horse", one],
            &["diff", "-o"],
            &["diff", one, one, "--nope"],
        ] {
            assert_eq!(run(args, "").status.code(), Some(2), "{args:?}");
        }
        // The option is wrong whether or not the file is there.
        let out = run(&["diff", "none.horse", one, "--nope"], "");
        assert!(text(&out.stderr).contains("unknown option `--nope`"));
    }
}

/// The seed that an SVG picture holds, as `draw`, `describe` and `diff` read it.
mod seed {
    use super::{run, scratch, text};
    use std::path::Path;

    const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
    const BEFORE: &str = include_str!("../../horsegirl-core/tests/edits/checkout/v0.horse");
    const AFTER: &str = include_str!("../../horsegirl-core/tests/edits/checkout/v1.horse");
    /// An edit after which a fresh layout moves things that a seed keeps.
    const MOVED: [&str; 2] = [
        include_str!("../../horsegirl-core/tests/edits/compiler/v0.horse"),
        include_str!("../../horsegirl-core/tests/edits/compiler/v1.horse"),
    ];

    fn write(path: &Path, content: &str) -> String {
        std::fs::write(path, content).expect("the file is written");
        path.display().to_string()
    }

    fn read(path: &str) -> String {
        std::fs::read_to_string(path).expect("the file is read")
    }

    /// `draw` of `file` to `out` with `extra`, and its standard error.
    fn draw(file: &str, out: &str, extra: &[&str]) -> String {
        let got = run(&[&["draw", file, "-o", out], extra].concat(), "");
        assert_eq!(got.status.code(), Some(0), "{}", text(&got.stderr));
        text(&got.stderr)
    }

    #[test]
    fn a_second_draw_writes_the_same_bytes_and_no_note() {
        let dir = scratch("seed_twice");
        let file = write(&dir.join("checkout.horse"), CHECKOUT);
        let out = dir.join("x.svg").display().to_string();
        draw(&file, &out, &[]);
        let first = read(&out);
        assert!(first.contains("<metadata id=\"horsegirl-seed\">"));
        let said = draw(&file, &out, &[]);
        assert_eq!(read(&out), first);
        assert!(!said.contains("N0900"), "{said}");
    }

    /// Draws `before`, then `after` over it. Returns the picture of `before`,
    /// the kept picture of `after`, and the fresh one.
    fn redrawn(test: &str, before: &str, after: &str) -> [String; 3] {
        let dir = scratch(test);
        let file = write(&dir.join("s.horse"), before);
        let out = dir.join("x.svg").display().to_string();
        draw(&file, &out, &[]);
        let seen = read(&out);
        write(&dir.join("s.horse"), after);
        draw(&file, &out, &[]);
        let kept = read(&out);
        let fresh = dir.join("fresh.svg").display().to_string();
        draw(&file, &fresh, &[]);
        // `--seed` with the earlier picture gives the same, and `--fresh` over
        // the kept picture gives the fresh one.
        let earlier = write(&dir.join("v0.svg"), &seen);
        let named = dir.join("named.svg").display().to_string();
        draw(&file, &named, &["--seed", &earlier]);
        assert_eq!(read(&named), kept);
        draw(&file, &out, &["--fresh"]);
        assert_eq!(read(&out), read(&fresh));
        [seen, kept, read(&fresh)]
    }

    /// The picture of `source` as the library lays it out from the seed of
    /// `seen`.
    fn from_seed_of(source: &str, seen: &str) -> String {
        let drawn = horsegirl_core::picture::pictures_seeded(
            source,
            "s",
            &horsegirl_core::theme::Theme::plain(),
            horsegirl_core::data::NONE,
            |wanted: &horsegirl_core::picture::Wanted| {
                horsegirl_core::lens::NamedSeed::read(
                    seen,
                    wanted.lens,
                    horsegirl_core::lens::SeedUnit::Px,
                    wanted.things,
                )
                .0
            },
        );
        drawn.expect("the file draws")[0].svg.clone()
    }

    #[test]
    fn a_draw_over_an_earlier_picture_keeps_its_places() {
        let [seen, kept, _] = redrawn("seed_edit", BEFORE, AFTER);
        assert_eq!(kept, from_seed_of(AFTER, &seen));
        let [seen, kept, fresh] = redrawn("seed_moved", MOVED[0], MOVED[1]);
        assert_eq!(kept, from_seed_of(MOVED[1], &seen));
        assert_ne!(kept, fresh);
    }

    #[test]
    fn a_picture_beside_the_file_is_the_earlier_one() {
        let dir = scratch("seed_beside");
        let file = write(&dir.join("s.horse"), MOVED[0]);
        assert_eq!(run(&["draw", &file], "").status.code(), Some(0));
        let beside = dir.join("s.svg").display().to_string();
        let seen = read(&beside);
        write(&dir.join("s.horse"), MOVED[1]);
        assert_eq!(run(&["draw", &file], "").status.code(), Some(0));
        assert_eq!(read(&beside), from_seed_of(MOVED[1], &seen));
    }

    #[test]
    fn describe_reads_the_picture_of_a_seed() {
        let dir = scratch("seed_describe");
        let file = write(&dir.join("s.horse"), MOVED[0]);
        let out = dir.join("x.svg").display().to_string();
        draw(&file, &out, &[]);
        write(&dir.join("s.horse"), MOVED[1]);
        draw(&file, &out, &[]);
        let svg = read(&out);
        let got = run(&["describe", "--seed", &out, &file], "");
        assert_eq!(got.status.code(), Some(0), "{}", text(&got.stderr));
        let said = text(&got.stdout);
        let (_, desc) = svg.split_once("<desc>").expect("a desc");
        let (desc, _) = desc.split_once("</desc>").expect("a desc");
        assert_eq!(said.trim_end(), desc.replace("&gt;", ">").trim_end());
        // With no seed, describe looks for none.
        let plain = run(&["describe", &file], "");
        assert_ne!(text(&plain.stdout), said);
    }

    #[test]
    fn several_pictures_each_read_their_own_file() {
        let dir = scratch("seed_several");
        let source = format!("{BEFORE}show matrix\nshow flow at depth 1\n");
        let file = write(&dir.join("s.horse"), &source);
        let out = dir.join("out").display().to_string();
        draw(&file, &out, &[]);
        let names = ["s-flow.svg", "s-matrix.svg", "s-flow-2.svg"];
        let first: Vec<String> = names.map(|n| read(&format!("{out}/{n}"))).into();
        let said = draw(&file, &out, &[]);
        let second: Vec<String> = names.map(|n| read(&format!("{out}/{n}"))).into();
        assert_eq!(first, second);
        assert!(!said.contains("N0900"), "{said}");
    }

    #[test]
    fn a_seed_that_is_not_used_is_a_note() {
        let dir = scratch("seed_note");
        let file = write(&dir.join("s.horse"), CHECKOUT);
        let out = dir.join("x.svg").display().to_string();
        draw(&file, &out, &[]);
        let plain = read(&out);
        // What an optimiser such as svgo leaves: no `<metadata>`.
        let (head, rest) = plain.split_once("<metadata").expect("a seed");
        let (_, tail) = rest.split_once("</metadata>\n").expect("its end");
        for (content, why) in [
            (format!("{head}{tail}"), "holds no seed"),
            (
                plain.replace("seed 1 flow px", "seed 2 flow px"),
                "format `2`",
            ),
            (
                plain.replacen("\nnode 0 ", "\nnode 99 ", 1),
                "the rank `99`",
            ),
        ] {
            write(&dir.join("x.svg"), &content);
            let said = draw(&file, &out, &[]);
            assert!(said.contains("note[N0900]"), "{said}");
            assert!(said.contains(why), "{said}");
            assert_eq!(read(&out), plain, "{why}");
        }
        write(&dir.join("x.svg"), "not a picture");
        let said = draw(&file, &out, &["--json"]);
        assert!(said.starts_with("{\"code\":\"N0900\""), "{said}");
    }

    #[test]
    fn diff_draws_the_first_version_from_the_seed() {
        let dir = scratch("seed_diff");
        let before = write(&dir.join("s.horse"), MOVED[1]);
        let after = write(
            &dir.join("b.horse"),
            &format!("{}Extra -> Sink\n", MOVED[1]),
        );
        // A picture of `a` that a reader saw: drawn over the picture of v0.
        let early = write(&dir.join("early.horse"), MOVED[0]);
        let seen = dir.join("a.svg").display().to_string();
        draw(&early, &seen, &[]);
        draw(&before, &seen, &[]);
        let plain = run(&["diff", &before, &after], "");
        let kept = run(&["diff", "--seed", &seen, &before, &after], "");
        assert_eq!(kept.status.code(), Some(0), "{}", text(&kept.stderr));
        assert_ne!(text(&kept.stdout), text(&plain.stdout));
        // A diff with no change is the picture of draw from that seed.
        let same = run(&["diff", "--seed", &seen, &before, &before], "");
        assert_eq!(text(&same.stdout), from_seed_of(MOVED[1], &read(&seen)));
    }

    #[test]
    fn a_note_is_said_once_and_stays_short() {
        let dir = scratch("seed_once");
        let file = write(
            &dir.join("s.horse"),
            &format!("A -> B\n{}", "show flow\n".repeat(200)),
        );
        let header = format!("horsegirl-seed {} flow px", "9".repeat(1_000_000));
        let seed = write(
            &dir.join("x.svg"),
            &format!("<metadata id=\"horsegirl-seed\">\n{header}\n</metadata>"),
        );
        let got = run(&["describe", "--seed", &seed, &file], "");
        assert_eq!(got.status.code(), Some(0));
        let said = text(&got.stderr);
        assert_eq!(said.matches("N0900").count(), 1, "{}", said.len());
        assert!(said.len() < 1000, "{}", said.len());
    }

    #[test]
    fn a_seed_for_a_lens_with_no_places_is_a_note() {
        let dir = scratch("seed_no_places");
        let file = write(&dir.join("s.horse"), "A -> B\nshow matrix\n");
        let seed = write(&dir.join("x.svg"), "<svg></svg>");
        let out = dir.join("out.svg").display().to_string();
        let said = draw(&file, &out, &["--seed", &seed]);
        assert!(said.contains("`show matrix` has no places"), "{said}");
        // The file that draw replaces is no seed that someone named.
        let said = draw(&file, &out, &[]);
        assert!(!said.contains("N0900"), "{said}");
    }

    #[test]
    fn a_picture_with_no_places_takes_no_seed() {
        let dir = scratch("seed_text");
        let file = write(&dir.join("s.horse"), CHECKOUT);
        let seed = write(&dir.join("x.svg"), "<svg></svg>");
        for (args, says) in [
            (
                vec!["--to", "text", "--seed", &seed],
                "text pictures take no seed",
            ),
            (
                vec!["--to", "text", "--fresh"],
                "text pictures take no seed",
            ),
            (vec!["--to", "mermaid", "--seed", &seed], "holds no places"),
            (vec!["--seed", &seed, "--fresh"], "remove one"),
        ] {
            let got = run(&[&["draw", &file], &args[..]].concat(), "");
            assert_eq!(got.status.code(), Some(2), "{args:?}");
            assert!(text(&got.stderr).contains(says), "{}", text(&got.stderr));
        }
        let gone = run(&["draw", &file, "--seed", "no.svg"], "");
        assert_eq!(gone.status.code(), Some(2));
        assert!(text(&gone.stderr).contains("no file is there"));
    }
}
