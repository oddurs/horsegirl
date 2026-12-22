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

use crate::diagnostic::Diagnostic;
use crate::format::format;
use crate::verify::{Found, verify};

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
    /// A marker with white space before or after it on its line.
    PaddedMarker { kind: String, line: usize },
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
            RegionError::PaddedMarker { kind, line } => write!(
                f,
                "line {line}: white space stands before or after the `{kind}` import marker; remove it, so that the marker is the whole line"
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
/// begin line with no end line, an end line with no begin line, or a marker
/// with white space around it.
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
        } else if [begin.as_str(), end.as_str()].contains(&text.trim()) {
            return Err(RegionError::PaddedMarker {
                kind: kind.to_owned(),
                line: line_no,
            });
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
/// the text of each line (or `None` when one file ended earlier). When only
/// line ends differ, each text holds its line end.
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
                return actual
                    .split_inclusive('\n')
                    .zip(expected.split_inclusive('\n'))
                    .zip(1..)
                    .find(|((a, e), _)| a != e)
                    .map(|((a, e), number)| (number, Some(a), Some(e)));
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
/// region in canonical horsegirl form. A link has a citation only when
/// `verify` accepts it, so a fresh import always passes `verify`.
///
/// # Errors
///
/// Returns the errors of the formatter when a fact does not parse.
pub fn cargo(workspace: &Workspace) -> Result<Imported, Vec<Diagnostic>> {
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

            let path = &member.manifest_path;
            let cited = dependency_lines(&member.manifest, dep.kind, key)
                .into_iter()
                .map(|line| format!("{base} @ {path}:{line}"))
                .find(|fact| citation_holds(fact, member));
            if let Some(fact) = cited {
                fact_lines.push(fact);
            } else {
                let problem = if can_cite(path) {
                    format!("could not find a line in `{path}`")
                } else {
                    format!("a citation cannot hold the path `{path}`")
                };
                diagnostics.push(format!(
                    "{problem} for dependency `{}` of `{name}`",
                    dep.name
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
    let body = format(&raw)?;
    let begin = begin_marker("cargo");
    let end = end_marker("cargo");
    Ok(Imported {
        text: format!("{begin}\n{body}{end}\n"),
        diagnostics,
    })
}

/// Whether the language reads `path` back from a citation as it is written.
fn can_cite(path: &str) -> bool {
    let mut read = false;
    let fact = format!("a -> b @ {path}:1");
    let holds = verify(&fact, |cited| {
        read = cited == path;
        Found::Text("a".to_owned())
    })
    .is_empty();
    holds && read
}

/// Whether `verify` accepts the citation of `fact` on the manifest of `member`.
fn citation_holds(fact: &str, member: &Member) -> bool {
    can_cite(&member.manifest_path)
        && verify(fact, |_| Found::Text(member.manifest.clone())).is_empty()
}

/// The 1-based numbers of the lines of `manifest` that declare `key` in a
/// `kind` dependency section: its own line, or the header of its table and
/// the `package` line in it.
fn dependency_lines(manifest: &str, kind: DependencyKind, key: &str) -> Vec<usize> {
    let section = kind.section();
    let mut found = Vec::new();
    // The key that declares the dependency in the current table.
    let mut wanted: Option<&str> = None;
    let mut string = None;
    for (line, number) in manifest.lines().zip(1..) {
        let inside_string = string.is_some();
        string = open_string(line, string);
        if inside_string {
            continue;
        }
        if line.trim_start().starts_with('[') {
            wanted = None;
            if let Some(header) = parse_table_header(line) {
                if header_is_dependency_table(header, section, key) {
                    found.push(number);
                    wanted = Some("package");
                } else if header_is_section(header, section) {
                    wanted = Some(key);
                }
            }
        } else if wanted.is_some_and(|wanted| line_declares_key(line, wanted)) {
            found.push(number);
        }
    }
    found
}

/// The delimiter of the multi-line string that is open after `line`, when
/// `open` is the one that was open before it.
fn open_string(line: &str, mut open: Option<&'static str>) -> Option<&'static str> {
    let mut rest = line;
    loop {
        if let Some(delimiter) = open {
            match after_string(rest, delimiter) {
                Some(after) => rest = after,
                None => return (delimiter.len() == 3).then_some(delimiter),
            }
        }
        rest = &rest[rest.find(['"', '\'', '#'])?..];
        let delimiter = ["\"\"\"", "'''", "\"", "'"]
            .into_iter()
            .find(|delimiter| rest.starts_with(delimiter))?;
        rest = &rest[delimiter.len()..];
        open = Some(delimiter);
    }
}

/// The text after the string that `delimiter` closes in `text`, if it does.
fn after_string<'a>(text: &'a str, delimiter: &str) -> Option<&'a str> {
    let mut escaped = false;
    for (pos, ch) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if ch == '\\' && delimiter.starts_with('"') {
            escaped = true;
        } else if text[pos..].starts_with(delimiter) {
            // A multi-line string can end in quotes of its own.
            return Some(text[pos + delimiter.len()..].trim_start_matches(ch));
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

/// Whether `header` is `section` or `target.<spec>.section`. The section of
/// `[workspace.dependencies]` declares no dependency of the member.
fn header_is_section(header: &str, section: &str) -> bool {
    ends_with_dot_segment(header, section).is_some_and(|prefix| {
        prefix.is_empty()
            || prefix
                .strip_prefix("target")
                .is_some_and(|rest| rest.trim_start().starts_with('.'))
    })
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

        let imported = cargo(&workspace).unwrap();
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
            dependency_lines(manifest, DependencyKind::Normal, "foo"),
            [5]
        );
        assert_eq!(
            dependency_lines(manifest, DependencyKind::Normal, "bar"),
            [6]
        );
        assert_eq!(
            dependency_lines(manifest, DependencyKind::Normal, "baz"),
            [8]
        );
        assert_eq!(dependency_lines(manifest, DependencyKind::Dev, "foo"), []);
    }

    #[test]
    fn dev_dependencies_is_not_normal_dependencies() {
        let manifest = "[dev-dependencies]\nfoo = { path = \"../foo\" }\n";
        assert_eq!(
            dependency_lines(manifest, DependencyKind::Normal, "foo"),
            []
        );
        assert_eq!(dependency_lines(manifest, DependencyKind::Dev, "foo"), [2]);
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
        let imported = cargo(&workspace).unwrap();
        assert_eq!(imported.diagnostics.len(), 1);
        assert!(imported.diagnostics[0].contains('a'));
        assert!(imported.diagnostics[0].contains('b'));
        assert!(imported.text.contains("a -> b\n"));
        assert!(!imported.text.contains('@'));
    }

    #[test]
    fn a_fact_that_does_not_parse_is_an_error() {
        let member = Member {
            name: "a\n}".to_owned(),
            manifest_path: "Cargo.toml".to_owned(),
            manifest: String::new(),
            dependencies: vec![],
        };
        let workspace = Workspace {
            members: vec![member],
        };
        assert!(cargo(&workspace).is_err());
    }

    #[test]
    fn a_quote_in_a_string_or_a_comment_opens_no_string() {
        for line in [
            "a = \"\\\"\\\"\\\"\"",
            "a = '\"\"\"'",
            "a = 1 # \"\"\"",
            "a = \"\"\"b\"\"\"\"\" # '''",
            "a = \"\"",
        ] {
            assert_eq!(open_string(line, None), None, "{line}");
        }
        assert_eq!(open_string("a = \"\"\"b", None), Some("\"\"\""));
        assert_eq!(open_string("b \\\"\"\"", Some("\"\"\"")), Some("\"\"\""));
        assert_eq!(open_string("b'''", Some("'''")), None);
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
