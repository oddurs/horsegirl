//! Importers: facts read from another source, written into a marked region.
//!
//! Each importer is pure and does no I/O. The host gathers the source files
//! inside the repository root and passes them here. Every importer shares the
//! region rules: a file holds at most one region of each kind, regions of
//! different kinds stand side by side, and only the lines inside the region
//! change on a new import.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;

use crate::format::format;

/// The opening marker line of a region of `kind`.
#[must_use]
pub fn begin_marker(kind: &str) -> String {
    format!("# import {kind} begin: written by horsegirl import {kind}. Edit outside this region.")
}

/// The closing marker line of a region of `kind`.
#[must_use]
pub fn end_marker(kind: &str) -> String {
    format!("# import {kind} end")
}

/// A malformed region in an existing file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegionError {
    /// Two regions of the same kind in one file.
    TwoRegions { kind: String, line: usize },
    /// A begin line with no matching end line.
    UnclosedBegin { kind: String, line: usize },
    /// An end line with no matching begin line.
    UnmatchedEnd { kind: String, line: usize },
}

impl fmt::Display for RegionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegionError::TwoRegions { kind, line } => write!(
                f,
                "line {line}: second `{kind}` import region; a file holds at most one region of each kind"
            ),
            RegionError::UnclosedBegin { kind, line } => write!(
                f,
                "line {line}: `{kind}` import begin line has no matching `# import {kind} end`"
            ),
            RegionError::UnmatchedEnd { kind, line } => write!(
                f,
                "line {line}: `# import {kind} end` has no matching begin line"
            ),
        }
    }
}

/// Replaces the region of `kind` in `existing` with `region`, or appends a
/// blank line and `region` when `existing` has none. No byte outside the
/// region changes.
///
/// # Errors
///
/// Returns [`RegionError`] when `existing` holds two regions of `kind`, a
/// begin line with no end line, or an end line with no begin line.
pub fn splice_region(existing: &str, kind: &str, region: &str) -> Result<String, RegionError> {
    let begin = begin_marker(kind);
    let end = end_marker(kind);
    let mut offset = 0;
    let mut line_no: usize = 0;
    let mut open: Option<(usize, usize)> = None;
    let mut found: Option<Range<usize>> = None;

    for raw_line in existing.split_inclusive('\n') {
        line_no += 1;
        let line_start = offset;
        let line_end = offset + raw_line.len();
        offset = line_end;
        let text = raw_line.trim_end_matches(['\r', '\n']);
        if text == begin {
            if let Some((_, first_line)) = open {
                return Err(RegionError::UnclosedBegin {
                    kind: kind.to_owned(),
                    line: first_line,
                });
            }
            if found.is_some() {
                return Err(RegionError::TwoRegions {
                    kind: kind.to_owned(),
                    line: line_no,
                });
            }
            open = Some((line_start, line_no));
        } else if text == end {
            if let Some((start, _)) = open.take() {
                found = Some(start..line_end);
            } else {
                return Err(RegionError::UnmatchedEnd {
                    kind: kind.to_owned(),
                    line: line_no,
                });
            }
        }
    }

    if let Some((_, first_line)) = open {
        return Err(RegionError::UnclosedBegin {
            kind: kind.to_owned(),
            line: first_line,
        });
    }

    if let Some(range) = found {
        let mut out = String::with_capacity(existing.len() - range.len() + region.len());
        out.push_str(&existing[..range.start]);
        out.push_str(region);
        out.push_str(&existing[range.end..]);
        Ok(out)
    } else if existing.is_empty() {
        Ok(region.to_owned())
    } else if existing.ends_with('\n') {
        Ok(format!("{existing}\n{region}"))
    } else {
        Ok(format!("{existing}\n\n{region}"))
    }
}

/// The first 1-based line number where `actual` and `expected` differ, with
/// the text of each line (or `None` when one file ended earlier).
#[must_use]
pub fn first_diff_line<'a>(
    actual: &'a str,
    expected: &'a str,
) -> Option<(usize, Option<&'a str>, Option<&'a str>)> {
    let mut a_lines = actual.lines();
    let mut e_lines = expected.lines();
    let mut line_no: usize = 0;
    loop {
        line_no += 1;
        match (a_lines.next(), e_lines.next()) {
            (Some(a), Some(e)) if a == e => {}
            (None, None) => {
                // Lines matched, but trailing newline or line endings may differ.
                if actual == expected {
                    return None;
                }
                return Some((line_no.saturating_sub(1).max(1), None, None));
            }
            (a, e) => return Some((line_no, a, e)),
        }
    }
}

/// The kind of a Cargo dependency.
///
/// The variant order is the output order for ties on target name: normal, dev,
/// build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DependencyKind {
    Normal,
    Dev,
    Build,
}

impl DependencyKind {
    fn label(self) -> &'static str {
        match self {
            DependencyKind::Normal => "",
            DependencyKind::Dev => "dev",
            DependencyKind::Build => "build",
        }
    }

    fn section(self) -> &'static str {
        match self {
            DependencyKind::Normal => "dependencies",
            DependencyKind::Dev => "dev-dependencies",
            DependencyKind::Build => "build-dependencies",
        }
    }
}

/// One dependency declared by a Cargo workspace member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// Package name of the dependency.
    pub name: String,
    /// Local key in `Cargo.toml` when renamed (`rename` in `cargo metadata`).
    pub rename: Option<String>,
    /// Normal, dev or build.
    pub kind: DependencyKind,
    /// Whether `cargo metadata` gave a `path` for this dependency.
    pub has_path: bool,
}

/// One member of a Cargo workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// Package name.
    pub name: String,
    /// Path to `Cargo.toml` relative to the repository root, using `/`.
    pub manifest_path: String,
    /// Contents of the member's `Cargo.toml`.
    pub manifest: String,
    /// Dependencies of the member from `cargo metadata`.
    pub dependencies: Vec<Dependency>,
}

/// A Cargo workspace as read by the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    pub members: Vec<Member>,
}

/// The output of an importer: the marked region and any warnings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    /// The complete region, including the begin and end marker lines, ending
    /// with `\n`.
    pub text: String,
    /// Warnings produced during the import.
    pub diagnostics: Vec<String>,
}

/// Writes the dependency graph of a Cargo workspace as a `cargo` import
/// region in canonical horsegirl form.
#[must_use]
pub fn cargo(workspace: &Workspace) -> Imported {
    let members: BTreeMap<&str, &Member> = workspace
        .members
        .iter()
        .map(|member| (member.name.as_str(), member))
        .collect();

    let mut fact_lines = Vec::new();
    let mut diagnostics = Vec::new();
    let mut linked: BTreeSet<&str> = BTreeSet::new();

    for (&name, member) in &members {
        let mut deps: Vec<&Dependency> = member
            .dependencies
            .iter()
            .filter(|dep| dep.has_path && members.contains_key(dep.name.as_str()))
            .collect();
        deps.sort_by(|a, b| (a.name.as_str(), a.kind).cmp(&(b.name.as_str(), b.kind)));

        let mut seen: BTreeSet<(&str, DependencyKind)> = BTreeSet::new();
        for dep in deps {
            if !seen.insert((dep.name.as_str(), dep.kind)) {
                continue;
            }
            linked.insert(name);
            linked.insert(dep.name.as_str());

            let key = dep.rename.as_deref().unwrap_or(dep.name.as_str());
            let from = quote_name(name);
            let to = quote_name(&dep.name);
            let label = dep.kind.label();
            let base = if label.is_empty() {
                format!("{from} -> {to}")
            } else {
                format!("{from} -> {to}: {label}")
            };

            if let Some(line) = find_dependency_line(&member.manifest, dep.kind, key) {
                fact_lines.push(format!("{base} @ {}:{line}", member.manifest_path));
            } else {
                diagnostics.push(format!(
                    "could not find a line in `{}` for dependency `{}` of `{}`",
                    member.manifest_path, dep.name, name
                ));
                fact_lines.push(base);
            }
        }
    }

    for &name in members.keys() {
        if !linked.contains(name) {
            fact_lines.push(quote_name(name));
        }
    }

    let raw = if fact_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", fact_lines.join("\n"))
    };
    let body = format(&raw).unwrap_or(raw);
    let begin = begin_marker("cargo");
    let end = end_marker("cargo");
    Imported {
        text: format!("{begin}\n{body}{end}\n"),
        diagnostics,
    }
}

/// Finds the 1-based line number of `key` in a `kind` dependency section of
/// `manifest`.
fn find_dependency_line(manifest: &str, kind: DependencyKind, key: &str) -> Option<usize> {
    let section = kind.section();
    let mut in_section = false;
    for (index, line) in manifest.lines().enumerate() {
        let number = index + 1;
        if let Some(header) = parse_table_header(line) {
            if header_is_dependency_table(header, section, key) {
                return Some(number);
            }
            in_section = header_is_section(header, section);
            continue;
        }
        if in_section && line_declares_key(line, key) {
            return Some(number);
        }
    }
    None
}

/// Extracts the trimmed header text of a TOML `[table]` header line, ignoring
/// `[[array]]` headers and trailing `#` comments.
fn parse_table_header(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') || trimmed.starts_with("[[") {
        return None;
    }
    let inner = &trimmed[1..];
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (pos, ch) in inner.char_indices() {
        if let Some(q) = quote {
            if q == '"' && escaped {
                escaped = false;
            } else if q == '"' && ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            ']' => {
                let after = inner[pos + 1..].trim();
                if after.is_empty() || after.starts_with('#') {
                    return Some(inner[..pos].trim());
                }
                return None;
            }
            _ => {}
        }
    }
    None
}

/// Whether `header` is `section` or ends in `.section`.
fn header_is_section(header: &str, section: &str) -> bool {
    ends_with_dot_segment(header, section).is_some()
}

/// Whether `header` is `[<section>.<key>]` or `[<prefix>.<section>.<key>]`,
/// with `<key>` bare or quoted.
fn header_is_dependency_table(header: &str, section: &str, key: &str) -> bool {
    let variants = [key.to_owned(), format!("\"{key}\""), format!("'{key}'")];
    variants.iter().any(|variant| {
        ends_with_dot_segment(header, variant)
            .is_some_and(|prefix| !prefix.is_empty() && header_is_section(prefix, section))
    })
}

/// If `header` equals `segment` or ends with `.` followed by `segment`,
/// returns the trimmed prefix before the dot (empty string when equal).
fn ends_with_dot_segment<'a>(header: &'a str, segment: &str) -> Option<&'a str> {
    let rest = header.strip_suffix(segment)?.trim_end();
    if rest.is_empty() {
        Some("")
    } else {
        rest.strip_suffix('.').map(str::trim_end)
    }
}

/// Whether `line` declares `key =`, `key.workspace =`, `"key" =`, or `'key' =`.
fn line_declares_key(line: &str, key: &str) -> bool {
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix(key)
        .or_else(|| {
            trimmed
                .strip_prefix('"')
                .and_then(|s| s.strip_prefix(key))
                .and_then(|s| s.strip_prefix('"'))
        })
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|s| s.strip_prefix(key))
                .and_then(|s| s.strip_prefix('\''))
        });
    let Some(rest) = rest else {
        return false;
    };
    let rest = rest.trim_start_matches([' ', '\t']);
    rest.starts_with('=') || rest.starts_with('.')
}

/// Quotes a thing name if it holds any reserved horsegirl character.
fn quote_name(name: &str) -> String {
    let needs_quotes = name.is_empty()
        || name.starts_with('#')
        || name.ends_with('?')
        || name.contains("->")
        || name
            .chars()
            .any(|c| matches!(c, ',' | ':' | '{' | '}' | '@' | '"'))
        || name.trim() != name;
    if needs_quotes {
        format!("\"{}\"", name.replace('"', "'"))
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(name: &str, kind: DependencyKind) -> Dependency {
        Dependency {
            name: name.to_owned(),
            rename: None,
            kind,
            has_path: true,
        }
    }

    #[test]
    fn imports_sorted_links_and_lone_members() {
        let workspace = Workspace {
            members: vec![
                Member {
                    name: "zeta".to_owned(),
                    manifest_path: "crates/zeta/Cargo.toml".to_owned(),
                    manifest: "[package]\nname = \"zeta\"\n".to_owned(),
                    dependencies: vec![],
                },
                Member {
                    name: "app".to_owned(),
                    manifest_path: "crates/app/Cargo.toml".to_owned(),
                    manifest: "\
[package]
name = \"app\"

[dev-dependencies]
core-lib = { path = \"../core-lib\" }

[dependencies]
core-lib = { path = \"../core-lib\" }
serde = \"1\"
alias-util = { package = \"util\", path = \"../util\" }

[build-dependencies]
build-helper = { path = \"../build-helper\" }
"
                    .to_owned(),
                    dependencies: vec![
                        Dependency {
                            name: "util".to_owned(),
                            rename: Some("alias-util".to_owned()),
                            kind: DependencyKind::Normal,
                            has_path: true,
                        },
                        dep("core-lib", DependencyKind::Dev),
                        dep("core-lib", DependencyKind::Normal),
                        dep("build-helper", DependencyKind::Build),
                        Dependency {
                            name: "serde".to_owned(),
                            rename: None,
                            kind: DependencyKind::Normal,
                            has_path: false,
                        },
                    ],
                },
                Member {
                    name: "core-lib".to_owned(),
                    manifest_path: "crates/core-lib/Cargo.toml".to_owned(),
                    manifest: "[package]\nname = \"core-lib\"\n".to_owned(),
                    dependencies: vec![],
                },
                Member {
                    name: "util".to_owned(),
                    manifest_path: "crates/util/Cargo.toml".to_owned(),
                    manifest: "[package]\nname = \"util\"\n".to_owned(),
                    dependencies: vec![],
                },
                Member {
                    name: "build-helper".to_owned(),
                    manifest_path: "crates/build-helper/Cargo.toml".to_owned(),
                    manifest: "[package]\nname = \"build-helper\"\n".to_owned(),
                    dependencies: vec![],
                },
            ],
        };

        let imported = cargo(&workspace);
        assert!(
            imported.diagnostics.is_empty(),
            "{:?}",
            imported.diagnostics
        );
        assert_eq!(
            imported.text,
            "\
# import cargo begin: written by horsegirl import cargo. Edit outside this region.
app -> build-helper: build @ crates/app/Cargo.toml:13
app -> core-lib @ crates/app/Cargo.toml:8
app -> core-lib: dev @ crates/app/Cargo.toml:5
app -> util @ crates/app/Cargo.toml:10
zeta
# import cargo end
"
        );
        assert_eq!(format(&imported.text).unwrap(), imported.text);
    }

    #[test]
    fn finds_workspace_target_subtable_quoted_and_crlf_lines() {
        let manifest = "[package]\r\nname = \"a\"\r\n\r\n[target.'cfg(unix)'.dependencies]\r\nfoo.workspace = true\r\n\"bar\" = { path = \"../bar\" }\r\n\r\n[dependencies.baz]\r\npath = \"../baz\"\r\n";
        assert_eq!(
            find_dependency_line(manifest, DependencyKind::Normal, "foo"),
            Some(5)
        );
        assert_eq!(
            find_dependency_line(manifest, DependencyKind::Normal, "bar"),
            Some(6)
        );
        assert_eq!(
            find_dependency_line(manifest, DependencyKind::Normal, "baz"),
            Some(8)
        );
        assert_eq!(
            find_dependency_line(manifest, DependencyKind::Dev, "foo"),
            None
        );
    }

    #[test]
    fn dev_dependencies_is_not_normal_dependencies() {
        let manifest = "[dev-dependencies]\nfoo = { path = \"../foo\" }\n";
        assert_eq!(
            find_dependency_line(manifest, DependencyKind::Normal, "foo"),
            None
        );
        assert_eq!(
            find_dependency_line(manifest, DependencyKind::Dev, "foo"),
            Some(2)
        );
    }

    #[test]
    fn uncited_dependency_warns_and_writes_link_without_citation() {
        let workspace = Workspace {
            members: vec![
                Member {
                    name: "a".to_owned(),
                    manifest_path: "a/Cargo.toml".to_owned(),
                    manifest: "[package]\nname = \"a\"\n".to_owned(),
                    dependencies: vec![dep("b", DependencyKind::Normal)],
                },
                Member {
                    name: "b".to_owned(),
                    manifest_path: "b/Cargo.toml".to_owned(),
                    manifest: "[package]\nname = \"b\"\n".to_owned(),
                    dependencies: vec![],
                },
            ],
        };
        let imported = cargo(&workspace);
        assert_eq!(imported.diagnostics.len(), 1);
        assert!(imported.diagnostics[0].contains('a'));
        assert!(imported.diagnostics[0].contains('b'));
        assert!(imported.text.contains("a -> b\n"));
        assert!(!imported.text.contains('@'));
    }

    #[test]
    fn splice_region_replaces_appends_and_keeps_other_kinds() {
        let region = format!(
            "{}\na -> b\n{}\n",
            begin_marker("cargo"),
            end_marker("cargo")
        );

        // Empty file: no leading blank line.
        assert_eq!(splice_region("", "cargo", &region).unwrap(), region);

        // Existing file with no region: appends blank line and region.
        let before = "show flow\n";
        assert_eq!(
            splice_region(before, "cargo", &region).unwrap(),
            format!("show flow\n\n{region}")
        );

        // Existing file with cargo region and another kind: only cargo region changes.
        let existing = format!(
            "# top\n{}\nold -> thing\n{}\n\n{}\nsvc -> db\n{}\nshow flow\n",
            begin_marker("cargo"),
            end_marker("cargo"),
            begin_marker("catalog"),
            end_marker("catalog"),
        );
        let replaced = splice_region(&existing, "cargo", &region).unwrap();
        assert_eq!(
            replaced,
            format!(
                "# top\n{region}\n{}\nsvc -> db\n{}\nshow flow\n",
                begin_marker("catalog"),
                end_marker("catalog"),
            )
        );
    }

    #[test]
    fn splice_region_rejects_malformed_regions() {
        let begin = begin_marker("cargo");
        let end = end_marker("cargo");
        let region = format!("{begin}\na -> b\n{end}\n");

        let two = format!("{begin}\na\n{end}\n{begin}\nb\n{end}\n");
        assert!(matches!(
            splice_region(&two, "cargo", &region),
            Err(RegionError::TwoRegions { .. })
        ));

        let unclosed = format!("{begin}\na -> b\n");
        assert!(matches!(
            splice_region(&unclosed, "cargo", &region),
            Err(RegionError::UnclosedBegin { .. })
        ));

        let stray_end = format!("a -> b\n{end}\n");
        assert!(matches!(
            splice_region(&stray_end, "cargo", &region),
            Err(RegionError::UnmatchedEnd { .. })
        ));
    }
}
