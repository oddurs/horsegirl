//! Integration tests for `horsegirl import cargo`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn horsegirl() -> Command {
    Command::new(env!("CARGO_BIN_EXE_horsegirl"))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn scratch(test: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("import")
        .join(test);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch directory is made");
    dir
}

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cargo_workspace")
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("destination dir is made");
    for entry in std::fs::read_dir(src).expect("source dir is read") {
        let entry = entry.expect("dir entry is read");
        let target = dst.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("file is copied");
        }
    }
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    horsegirl()
        .current_dir(dir)
        .args(args)
        .output()
        .expect("horsegirl runs")
}

#[test]
fn fixture_workspace_imports_byte_for_byte_and_passes_check_verify_and_fmt() {
    let fixture = fixture_dir();
    let expected =
        std::fs::read_to_string(fixture.join("expected.horse")).expect("expected.horse is read");
    let dir = scratch("fixture_byte_for_byte");
    let out_file = dir.join("arch.horse");

    let out = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            fixture.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", text(&out.stderr));
    let written = std::fs::read_to_string(&out_file).expect("arch.horse is read");
    assert_eq!(written, expected);

    // Criterion 1: check reports 0 errors.
    let check = horsegirl()
        .args(["check", out_file.to_str().unwrap()])
        .output()
        .expect("check runs");
    assert_eq!(
        check.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        text(&check.stdout),
        text(&check.stderr)
    );

    // Criterion 1: verify --root reports 0 diagnostics.
    let verify = horsegirl()
        .args([
            "verify",
            "--root",
            fixture.to_str().unwrap(),
            "--json",
            out_file.to_str().unwrap(),
        ])
        .output()
        .expect("verify runs");
    assert_eq!(
        verify.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        text(&verify.stdout),
        text(&verify.stderr)
    );
    assert_eq!(text(&verify.stdout), "");

    // Criterion 2: fmt --check exits 0.
    let fmt = horsegirl()
        .args(["fmt", "--check", out_file.to_str().unwrap()])
        .output()
        .expect("fmt runs");
    assert_eq!(fmt.status.code(), Some(0), "stderr: {}", text(&fmt.stderr));
}

#[test]
fn imports_this_repository_and_passes_verify() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let dir = scratch("this_repo");
    let out_file = dir.join("workspace.horse");

    let out = run_in(
        &repo_root,
        &["import", "cargo", "--into", out_file.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(0), "stderr: {}", text(&out.stderr));
    let written = std::fs::read_to_string(&out_file).expect("workspace.horse is read");
    assert!(written.contains("horsegirl -> horsegirl-core @ crates/horsegirl/Cargo.toml:"));
    assert!(
        written.contains("horsegirl-bench -> horsegirl-core @ crates/horsegirl-bench/Cargo.toml:")
    );
    assert!(
        written.contains("horsegirl-wasm -> horsegirl-core @ crates/horsegirl-wasm/Cargo.toml:")
    );

    let verify = horsegirl()
        .args([
            "verify",
            "--root",
            repo_root.to_str().unwrap(),
            out_file.to_str().unwrap(),
        ])
        .output()
        .expect("verify runs");
    assert_eq!(
        verify.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        text(&verify.stdout),
        text(&verify.stderr)
    );
}

#[test]
fn workspace_in_subfolder_of_git_repo_verifies_without_root_flag() {
    let dir = scratch("subfolder_git_repo");
    std::fs::create_dir_all(dir.join(".git")).expect(".git dir is made");
    let sub = dir.join("services/rust");
    copy_dir(&fixture_dir(), &sub);
    let out_file = dir.join("arch.horse");

    // Run from outside the fixture repository to prove `--into` finds `.git`.
    let out = horsegirl()
        .args([
            "import",
            "cargo",
            "--into",
            out_file.to_str().unwrap(),
            sub.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", text(&out.stderr));
    let written = std::fs::read_to_string(&out_file).expect("arch.horse is read");
    assert!(written.contains("@ services/rust/crates/app/Cargo.toml:"));

    // Verify with no --root flag.
    let verify = horsegirl()
        .args(["verify", out_file.to_str().unwrap()])
        .output()
        .expect("verify runs");
    assert_eq!(
        verify.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        text(&verify.stdout),
        text(&verify.stderr)
    );
}

#[test]
fn idempotent_import_check_detects_new_dependency_and_missing_into_exits_2() {
    // --check without --into exits 2.
    let bad = horsegirl()
        .args(["import", "cargo", "--check"])
        .output()
        .expect("import runs");
    assert_eq!(bad.status.code(), Some(2));

    let dir = scratch("idempotent_and_check");
    copy_dir(&fixture_dir(), &dir);
    let out_file = dir.join("arch.horse");
    let manifest = dir.join("Cargo.toml");

    // First import.
    let first = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("first import runs");
    assert_eq!(first.status.code(), Some(0));
    let bytes_first = std::fs::read(&out_file).expect("read first");

    // Second import changes no byte.
    let second = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("second import runs");
    assert_eq!(second.status.code(), Some(0));
    let bytes_second = std::fs::read(&out_file).expect("read second");
    assert_eq!(bytes_first, bytes_second);

    // --check exits 0 when unchanged.
    let check_ok = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            "--check",
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("check runs");
    assert_eq!(
        check_ok.status.code(),
        Some(0),
        "stderr: {}",
        text(&check_ok.stderr)
    );

    // Add a dependency on another member to standalone.
    let standalone_manifest = dir.join("crates/standalone/Cargo.toml");
    let mut content = std::fs::read_to_string(&standalone_manifest).expect("read standalone");
    content.push_str("\n[dependencies]\nutil = { path = \"../util\" }\n");
    std::fs::write(&standalone_manifest, content).expect("write standalone");

    // --check now exits 1 and writes nothing.
    let check_drift = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            "--check",
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("check drift runs");
    assert_eq!(check_drift.status.code(), Some(1));
    assert!(text(&check_drift.stderr).contains("differs at line"));
    assert_eq!(std::fs::read(&out_file).expect("unchanged"), bytes_first);
}

#[test]
fn swapping_sibling_dependency_lines_makes_check_exit_1() {
    let dir = scratch("swap_siblings");
    copy_dir(&fixture_dir(), &dir);
    let out_file = dir.join("arch.horse");
    let manifest = dir.join("Cargo.toml");

    let first = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(first.status.code(), Some(0));

    // Trade places of the two member dependency lines in app/Cargo.toml.
    let app_manifest = dir.join("crates/app/Cargo.toml");
    let content = std::fs::read_to_string(&app_manifest).expect("read app");
    let swapped = content.replace(
        "core-lib = { path = \"../core-lib\" }\nutil-alias = { package = \"util\", path = \"../util\" }",
        "util-alias = { package = \"util\", path = \"../util\" }\ncore-lib = { path = \"../core-lib\" }",
    );
    assert_ne!(content, swapped);
    std::fs::write(&app_manifest, swapped).expect("write swapped");

    let check = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            "--check",
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("check runs");
    assert_eq!(check.status.code(), Some(1));
}

#[test]
fn lines_before_and_after_region_keep_every_byte() {
    let dir = scratch("preserve_surrounding");
    let fixture = fixture_dir();
    let out_file = dir.join("arch.horse");

    let before = "# Hand-written header\napp { owner: Core }\n\n";
    let after = "\n# Hand-written footer\nshow flow\n";
    let initial = format!(
        "{before}# import cargo begin: written by horsegirl import cargo. Edit outside this region.\nold -> stale\n# import cargo end\n{after}"
    );
    std::fs::write(&out_file, initial).expect("write initial");

    let out = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            fixture.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", text(&out.stderr));

    let expected_region =
        std::fs::read_to_string(fixture.join("expected.horse")).expect("expected.horse");
    let actual = std::fs::read_to_string(&out_file).expect("read updated");
    assert_eq!(actual, format!("{before}{expected_region}{after}"));

    let fmt = horsegirl()
        .args(["fmt", "--check", out_file.to_str().unwrap()])
        .output()
        .expect("fmt runs");
    assert_eq!(fmt.status.code(), Some(0), "stderr: {}", text(&fmt.stderr));
}

#[test]
fn malformed_regions_exit_1_and_leave_file_unchanged() {
    let dir = scratch("malformed_regions");
    let fixture = fixture_dir();

    let two_regions = dir.join("two.horse");
    let two_text = "\
# import cargo begin: written by horsegirl import cargo. Edit outside this region.
a -> b
# import cargo end

# import cargo begin: written by horsegirl import cargo. Edit outside this region.
c -> d
# import cargo end
";
    std::fs::write(&two_regions, two_text).expect("write two");

    let out_two = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            fixture.to_str().unwrap(),
            "--into",
            two_regions.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out_two.status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(&two_regions).expect("read two"),
        two_text
    );

    let unclosed = dir.join("unclosed.horse");
    let unclosed_text = "\
# import cargo begin: written by horsegirl import cargo. Edit outside this region.
a -> b
";
    std::fs::write(&unclosed, unclosed_text).expect("write unclosed");

    let out_unclosed = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            fixture.to_str().unwrap(),
            "--into",
            unclosed.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out_unclosed.status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(&unclosed).expect("read unclosed"),
        unclosed_text
    );
}

#[test]
fn missing_and_failing_cargo_exit_1_and_leave_into_unchanged() {
    let dir = scratch("cargo_failures");
    let fixture = fixture_dir();
    let out_file = dir.join("arch.horse");
    let original = "show flow\n";
    std::fs::write(&out_file, original).expect("write original");

    // Missing cargo on PATH.
    let empty_bin = dir.join("empty-bin");
    std::fs::create_dir_all(&empty_bin).expect("empty bin dir");
    let missing = horsegirl()
        .env("PATH", &empty_bin)
        .args([
            "import",
            "cargo",
            "--root",
            fixture.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(missing.status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(&out_file).expect("read unchanged"),
        original
    );

    // Fake cargo that exits 1.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let fake_bin = dir.join("fake-bin");
        std::fs::create_dir_all(&fake_bin).expect("fake bin dir");
        let fake_cargo = fake_bin.join("cargo");
        std::fs::write(
            &fake_cargo,
            "#!/bin/sh\necho 'boom from cargo' >&2\nexit 1\n",
        )
        .expect("write fake cargo");
        let mut perms = std::fs::metadata(&fake_cargo)
            .expect("metadata")
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&fake_cargo, perms).expect("chmod");

        let failing = horsegirl()
            .env("PATH", &fake_bin)
            .args([
                "import",
                "cargo",
                "--root",
                fixture.to_str().unwrap(),
                "--into",
                out_file.to_str().unwrap(),
                fixture.join("Cargo.toml").to_str().unwrap(),
            ])
            .output()
            .expect("import runs");
        assert_eq!(failing.status.code(), Some(1));
        assert!(text(&failing.stderr).contains("boom from cargo"));
        assert_eq!(
            std::fs::read_to_string(&out_file).expect("read unchanged"),
            original
        );
    }
}

#[cfg(unix)]
#[test]
fn symlinked_member_manifest_outside_root_warns_and_writes_others() {
    use std::os::unix::fs::symlink;

    let dir = scratch("symlink_outside");
    let root = dir.join("repo");
    copy_dir(&fixture_dir(), &root);

    let outside = dir.join("outside");
    std::fs::create_dir_all(&outside).expect("outside dir");
    let outside_manifest = outside.join("Cargo.toml");
    let member_manifest = root.join("crates/standalone/Cargo.toml");
    std::fs::rename(&member_manifest, &outside_manifest).expect("move manifest outside");
    symlink(&outside_manifest, &member_manifest).expect("symlink manifest");

    let out_file = root.join("arch.horse");
    let out = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            root.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            root.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", text(&out.stderr));
    let stderr = text(&out.stderr);
    assert!(
        stderr.contains("standalone"),
        "warning should name `standalone`, got: {stderr}"
    );
    let written = std::fs::read_to_string(&out_file).expect("read arch.horse");
    assert!(written.contains("app -> core-lib"));
    assert!(!written.contains("standalone"));
}

#[test]
fn manifest_line_shift_triggers_e0703_and_reimport_fixes_it() {
    let dir = scratch("line_shift_e0703");
    copy_dir(&fixture_dir(), &dir);
    let out_file = dir.join("arch.horse");
    let manifest = dir.join("Cargo.toml");

    let first = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("first import runs");
    assert_eq!(first.status.code(), Some(0));

    // Insert a comment line at the top of app/Cargo.toml.
    let app_manifest = dir.join("crates/app/Cargo.toml");
    let old = std::fs::read_to_string(&app_manifest).expect("read app");
    std::fs::write(&app_manifest, format!("# shifted\n{old}")).expect("write shifted");

    // verify on the old import reports at least one E0703.
    let verify_old = horsegirl()
        .args([
            "verify",
            "--root",
            dir.to_str().unwrap(),
            out_file.to_str().unwrap(),
        ])
        .output()
        .expect("verify old runs");
    assert_eq!(verify_old.status.code(), Some(1));
    assert!(
        text(&verify_old.stdout).contains("E0703"),
        "stdout: {}",
        text(&verify_old.stdout)
    );

    // Re-import and verify reports 0 errors.
    let second = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            dir.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            manifest.to_str().unwrap(),
        ])
        .output()
        .expect("second import runs");
    assert_eq!(second.status.code(), Some(0));

    let verify_new = horsegirl()
        .args([
            "verify",
            "--root",
            dir.to_str().unwrap(),
            out_file.to_str().unwrap(),
        ])
        .output()
        .expect("verify new runs");
    assert_eq!(
        verify_new.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        text(&verify_new.stdout),
        text(&verify_new.stderr)
    );
}

#[test]
fn manifest_outside_root_exits_1_and_writes_nothing() {
    let dir = scratch("manifest_outside_root");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).expect("root dir");
    let out_file = root.join("arch.horse");
    let original = "show flow\n";
    std::fs::write(&out_file, original).expect("write original");

    let fixture = fixture_dir();
    let out = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            root.to_str().unwrap(),
            "--into",
            out_file.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(&out_file).expect("read unchanged"),
        original
    );
}

#[test]
fn stdout_without_into_prints_region() {
    let fixture = fixture_dir();
    let expected = std::fs::read_to_string(fixture.join("expected.horse")).expect("expected.horse");
    let out = horsegirl()
        .args([
            "import",
            "cargo",
            "--root",
            fixture.to_str().unwrap(),
            fixture.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .expect("import runs");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", text(&out.stderr));
    assert_eq!(text(&out.stdout), expected);
}
