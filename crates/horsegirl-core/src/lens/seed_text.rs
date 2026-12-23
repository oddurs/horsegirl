//! The named seed as text: the `<metadata>` element of an SVG picture.
//!
//! The element holds one entry on each line. The name of a thing comes last on
//! its line, so a name with spaces needs no rule of its own:
//!
//! ```text
//! horsegirl-seed 1 flow px
//! no-ports
//! no-heads-apart
//! node <rank> <centre> <name>
//! group <top> <bottom> <name>
//! link <place> <room> <port> <port> <bend,bend> <name> -> <name>
//! ```
//!
//! In a name, `\\` is a backslash and `\<hex>;` is a `"` or a character that
//! XML cannot hold or does not keep.
//!
//! A port and a bend list that are absent are `-`. A bend is `rank:centre`.
//! `no-ports` is there only when [`NamedSeed::no_ports`] is set, and
//! `no-heads-apart` only when [`NamedSeed::no_heads_apart`] is set.

use std::fmt::Write as _;

use crate::format::bare;
use crate::svg::escape;

use super::{LinkKey, LinkSeed, NamedSeed, SeedUnit};

const OPEN: &str = "<metadata id=\"horsegirl-seed\"";
const CLOSE: &str = "</metadata>";
const FORMAT: &str = "horsegirl-seed";
const VERSION: &str = "1";

/// The largest centre, edge or room that a seed can state. A layout places
/// nothing near it, and a larger number can only come from a damaged file.
const LIMIT: f64 = 1e7;

impl NamedSeed {
    /// The `<metadata>` element that holds this seed, with its line feed.
    pub(crate) fn metadata(&self) -> String {
        let mut out = format!("{FORMAT} {VERSION} {} {}\n", self.lens, self.unit.as_str());
        if self.no_ports {
            out.push_str("no-ports\n");
        }
        if self.no_heads_apart {
            out.push_str("no-heads-apart\n");
        }
        // A `String` takes every write.
        for (name, &(rank, centre)) in &self.nodes {
            let _ = writeln!(out, "node {rank} {} {}", exact(centre), quoted(name));
        }
        for (name, &(top, bottom)) in &self.groups {
            let (top, bottom) = (exact(top), exact(bottom));
            let _ = writeln!(out, "group {top} {bottom} {}", quoted(name));
        }
        for (key, link) in &self.links {
            let _ = write!(out, "link {} {}", key.place, exact(link.room));
            for port in link.ports {
                match port {
                    Some(port) => {
                        let _ = write!(out, " {}", exact(port));
                    }
                    None => out.push_str(" -"),
                }
            }
            out.push(' ');
            if link.bends.is_empty() {
                out.push('-');
            }
            for (i, &(rank, centre)) in link.bends.iter().enumerate() {
                let comma = if i == 0 { "" } else { "," };
                let _ = write!(out, "{comma}{rank}:{}", exact(centre));
            }
            let _ = writeln!(out, " {} -> {}", quoted(&key.from), quoted(&key.to));
        }
        format!("{OPEN}>\n{}{CLOSE}\n", escape(&out))
    }

    /// Reads the seed of `svg`, a picture that may be edited or damaged, for a
    /// picture of `lens` in `unit` of a file with `things` things.
    ///
    /// The note is what the reader must hear: why there is no seed, or why an
    /// entry of it is not used. It is a clause with no capital and no period.
    #[must_use]
    pub fn read(
        svg: &str,
        lens: &str,
        unit: SeedUnit,
        things: usize,
    ) -> (Option<Self>, Option<String>) {
        let refuse = |why: String| (None, Some(why));
        let Some(body) = svg
            .split_once(OPEN)
            .and_then(|(_, rest)| rest.split_once('>'))
            .and_then(|(_, rest)| rest.split_once(CLOSE))
        else {
            return refuse("it holds no seed; SVGO and most editors remove it".to_owned());
        };
        let body = unescape(body.0);
        let mut lines = body
            .lines()
            .map(str::trim_ascii)
            .filter(|line| !line.is_empty());
        let header: Vec<&str> = lines.next().unwrap_or("").split(' ').collect();
        let [FORMAT, version, was_lens, was_unit] = header[..] else {
            return refuse("its seed has no header that can be read".to_owned());
        };
        if version != VERSION {
            return refuse(format!(
                "its seed has format `{}`, and this version reads format {VERSION}",
                echo(version)
            ));
        }
        if was_lens != lens {
            return refuse(format!(
                "its seed is for `show {}`, not `show {lens}`",
                echo(was_lens)
            ));
        }
        if was_unit != unit.as_str() {
            return refuse(format!(
                "its seed is in `{}`, and the picture is in {}",
                echo(was_unit),
                unit.as_str()
            ));
        }
        let mut seed = Self {
            // A picture file keeps no order of a storyline.
            slots: Vec::new(),
            lens: lens.to_owned(),
            unit,
            nodes: std::collections::BTreeMap::new(),
            groups: std::collections::BTreeMap::new(),
            links: std::collections::BTreeMap::new(),
            keep: false,
            no_ports: false,
            no_heads_apart: false,
        };
        let (mut dropped, mut first) = (0usize, None);
        for line in lines {
            if let Err(why) = entry(&mut seed, line, things) {
                dropped += 1;
                first.get_or_insert(why);
            }
        }
        let note = first.map(|why| match dropped {
            1 => format!("1 entry of its seed is not used: {why}"),
            n => format!("{n} entries of its seed are not used, the first because of {why}"),
        });
        (Some(seed), note)
    }
}

/// Adds the entry that `line` states to `seed`, or says why it cannot.
fn entry(seed: &mut NamedSeed, line: &str, things: usize) -> Result<(), String> {
    const BAD: &str = "a line that cannot be read";
    let bad = || BAD.to_owned();
    if line == "no-ports" {
        seed.no_ports = true;
        return Ok(());
    }
    if line == "no-heads-apart" {
        seed.no_heads_apart = true;
        return Ok(());
    }
    let (kind, rest) = line.split_once(' ').ok_or_else(bad)?;
    match kind {
        "node" | "group" => {
            let mut fields = rest.splitn(3, ' ');
            let (Some(a), Some(b), Some(name)) = (fields.next(), fields.next(), fields.next())
            else {
                return Err(bad());
            };
            let name = read_name(name);
            if kind == "node" {
                seed.nodes.insert(name, (rank(a, things)?, number(b)?));
            } else {
                seed.groups.insert(name, (number(a)?, number(b)?));
            }
        }
        "link" => {
            let mut fields = rest.splitn(6, ' ');
            let (Some(place), Some(room), Some(start), Some(end), Some(bends), Some(names)) = (
                fields.next(),
                fields.next(),
                fields.next(),
                fields.next(),
                fields.next(),
                fields.next(),
            ) else {
                return Err(bad());
            };
            let port = |text: &str| match text {
                "-" => Ok(None),
                text => number(text).map(Some),
            };
            let (from, to) = ends(names).ok_or_else(bad)?;
            let mut found = LinkSeed {
                bends: Vec::new(),
                ports: [port(start)?, port(end)?],
                room: number(room)?,
            };
            if bends != "-" {
                for bend in bends.split(',') {
                    let (at, centre) = bend.split_once(':').ok_or_else(bad)?;
                    found.bends.push((rank(at, things)?, number(centre)?));
                }
            }
            let key = LinkKey {
                from: read_name(from),
                to: read_name(to),
                place: place.parse().map_err(|_| bad())?,
            };
            seed.links.insert(key, found);
        }
        _ => return Err(bad()),
    }
    Ok(())
}

fn number(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(n) if n.is_finite() && n.abs() <= LIMIT => Ok(n),
        Ok(_) => Err(format!(
            "the number `{}`, which is not finite or is over {LIMIT}",
            echo(text)
        )),
        Err(_) => Err(format!("`{}`, which is not a number", echo(text))),
    }
}

fn rank(text: &str, things: usize) -> Result<usize, String> {
    match text.parse::<usize>() {
        Ok(rank) if rank < things => Ok(rank),
        _ => Err(format!(
            "the rank `{}`, which is not below the {things} things of the file",
            echo(text)
        )),
    }
}

/// `value` with the fewest decimals that read back to it.
///
/// `{}` for `f64` gives such a text too, but its shortest form costs the
/// WebAssembly package 10 KB of code that nothing else uses, so this one asks
/// for a count of decimals and checks it: a whole number below 2^53 over a
/// power of ten divides to the value that the reader parses.
fn exact(value: f64) -> String {
    let mut scale = 1.0_f64;
    for decimals in 0..=15 {
        let whole = (value * scale).round();
        if whole.abs() < 9e15 && (whole / scale).to_bits() == value.to_bits() {
            return format!("{value:.decimals$}");
        }
        scale *= 10.0;
    }
    // Every digit that sets two values apart, for a value with no short form.
    format!("{value:.40}")
}

/// The most characters of a token of a seed that a note repeats.
const ECHO: usize = 40;

/// `token` as a note can repeat it. A seed is a file that anything can write,
/// so a note keeps it short, and writes each control character and each
/// character outside ASCII, such as a bidirectional mark, as an escape.
fn echo(token: &str) -> String {
    let mut escaped = token.chars().flat_map(char::escape_default);
    let mut out: String = escaped.by_ref().take(ECHO).collect();
    if escaped.next().is_some() {
        out.push_str("...");
    }
    out
}

/// A name as the formatter writes it: in quotes when a bare text would not
/// read as the same name.
fn quoted(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 2);
    let quotes = !bare(name);
    if quotes {
        out.push('"');
    }
    for c in name.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            // XML has no form for most control characters, and turns a
            // carriage return into a line feed. A `"` would end the quotes.
            '\0'..='\x1f' | '"' | '\u{fffe}' | '\u{ffff}' => {
                let _ = write!(out, "\\{:x};", u32::from(c));
            }
            c => out.push(c),
        }
    }
    if quotes {
        out.push('"');
    }
    out
}

/// The length of the longest `<hex>;`: six digits and the `;`.
const CODE: usize = 7;

/// The name that [`quoted`] wrote as `text`.
fn read_name(text: &str) -> String {
    let mut rest = unquoted(text);
    let mut out = String::with_capacity(rest.len());
    while let Some((before, after)) = rest.split_once('\\') {
        out.push_str(before);
        let (c, after) = match after.strip_prefix('\\') {
            Some(after) => ('\\', after),
            None => coded(after).unwrap_or(('\\', after)),
        };
        out.push(c);
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The character of `<hex>;` at the start of `text`, and the text after it.
/// The search for the `;` is short, so that a name takes time in proportion to
/// its length.
fn coded(text: &str) -> Option<(char, &str)> {
    let end = text.bytes().take(CODE).position(|b| b == b';')?;
    let c = u32::from_str_radix(&text[..end], 16).ok()?;
    Some((char::from_u32(c)?, &text[end + 1..]))
}

fn unquoted(text: &str) -> &str {
    let inside = text.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
    inside.unwrap_or(text)
}

/// The two names of `from -> to`, as they are written. A name in quotes can
/// hold `->`.
fn ends(text: &str) -> Option<(&str, &str)> {
    if let Some(rest) = text.strip_prefix('"')
        && let Some((from, rest)) = rest.split_once('"')
        && let Some(to) = rest.strip_prefix(" -> ")
    {
        return Some((&text[..from.len() + 2], to));
    }
    text.split_once(" -> ")
}

/// The text of the element. `&amp;` is last, so that `&amp;lt;` reads as the
/// name `&lt;`.
fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::exact;

    #[test]
    fn the_choices_of_a_picture_read_back() {
        use super::{CLOSE, NamedSeed, OPEN, SeedUnit};

        let text = format!("{OPEN}>\nhorsegirl-seed 1 flow px\n{CLOSE}\n");
        let read = |text: &str| NamedSeed::read(text, "flow", SeedUnit::Px, 0).0.unwrap();
        let mut seed = read(&text);
        assert!(!seed.no_ports && !seed.no_heads_apart);
        (seed.no_ports, seed.no_heads_apart) = (true, true);
        let again = read(&seed.metadata());
        assert!(again.no_ports && again.no_heads_apart);
    }

    #[test]
    fn a_number_reads_back_to_the_same_value_and_is_short() {
        for (value, text) in [(0.0, "0"), (78.0, "78"), (-0.5, "-0.5"), (97.06, "97.06")] {
            assert_eq!(exact(value), text);
        }
        let mut bits = 0x2545_f491_4f6c_dd1d_u64;
        for _ in 0..20_000 {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            // Sums and quotients, as a layout makes them.
            let part = f64::from(u32::try_from(bits % 100_000_000).unwrap());
            for value in [
                part / 100.0 + 0.1 + 0.2,
                part / 7.0,
                -part / 3e3,
                1e-13 * part,
            ] {
                assert_eq!(exact(value).parse::<f64>(), Ok(value), "{value:e}");
            }
        }
        assert_eq!(exact(1e7), "10000000");
    }
}
