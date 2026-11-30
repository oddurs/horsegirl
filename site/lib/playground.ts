// The parts of the playground that need no browser: the source in the URL
// hash, the spans of a diagnostic in the editor, and the edits of a fix. The
// core in WebAssembly reads horsegirl source. The one exception is the lens
// tab, which splits a show line into words to replace its lens.
import type { Diagnostic, Edit, Position } from "horsegirl";
import { escapeHtml } from "./highlight.ts";

// The lenses that the core draws today, in the order of the language card.
export const lenses = [
  { value: "flow", label: "Flow" },
  { value: "sequence", label: "Sequence" },
  { value: "lanes", label: "Lanes" },
] as const;

export const themes = [
  { value: "plain", label: "Plain" },
  { value: "rosette", label: "Rosette" },
  { value: "blueprint", label: "Blueprint" },
  { value: "ink", label: "Ink" },
] as const;

export type ThemeName = (typeof themes)[number]["value"];

// encodeURIComponent keeps every character, so the hash gives back the source
// byte for byte, and a short source stays readable in the address bar.
export function encodeSource(source: string): string {
  return `#${encodeURIComponent(source)}`;
}

export type Decoded = { source: string } | { error: string } | null;

// null means the hash holds no source. A hash that is not percent-encoded
// UTF-8 gives an error the page shows, and the editor keeps what it has.
export function decodeHash(hash: string): Decoded {
  const raw = hash.startsWith("#") ? hash.slice(1) : hash;
  if (raw === "") return null;
  try {
    return { source: decodeURIComponent(raw) };
  } catch (error) {
    if (!(error instanceof URIError)) throw error;
    return {
      error:
        "The address holds no source this page can read: it is not percent-encoded UTF-8. Edit the source to replace it.",
    };
  }
}

// The UTF-16 offset of a position of the core. Lines and columns start at 1,
// and a column counts Unicode scalar values, as docs/diagnostics.md states.
// A position past the end of its line or of the text stops there.
export function offsetOf(text: string, { line, column }: Position): number {
  let at = 0;
  for (let n = 1; n < line; n++) {
    const end = text.indexOf("\n", at);
    if (end < 0) return text.length;
    at = end + 1;
  }
  for (let c = 1; c < column && at < text.length && text[at] !== "\n"; c++) {
    at += (text.codePointAt(at) ?? 0) > 0xffff ? 2 : 1;
  }
  return at;
}

// Applies the edits of one fix. The edits of a fix do not overlap, so they go
// in from the last to the first and each keeps the offsets of the ones before.
export function applyEdits(text: string, edits: readonly Edit[]): string {
  const placed = edits
    .map((edit) => ({
      start: offsetOf(text, edit.span.start),
      end: offsetOf(text, edit.span.end),
      text: edit.text,
    }))
    .sort((a, b) => b.start - a.start);
  let out = text;
  for (const edit of placed) out = out.slice(0, edit.start) + edit.text + out.slice(edit.end);
  return out;
}

// The lenses that draw one story and so take `of <story>`.
const storyLenses: readonly string[] = ["sequence", "lanes"];

// The source with the lens of its first show line set to `lens`, or with a
// line `show <lens>` added at the end, and the number of that line. Every
// other clause of the line stays, because each clause works with each lens.
// The `of`, `from` or `by` clause stays only when the new lens takes it. A
// story lens with no story then gets one from the fix of E0303.
export function withLens(source: string, lens: string): { text: string; line: number } {
  const lines = source.split("\n");
  const at = lines.findIndex((line) => /^[ \t]*show(?:[ \t]|$)/.test(line));
  if (at >= 0) {
    lines[at] = showWithLens(lines[at] ?? "", lens);
    return { text: lines.join("\n"), line: at + 1 };
  }
  const body = source.replace(/\s+$/, "");
  const text = `${body}${body === "" ? "" : "\n\n"}show ${lens}\n`;
  return { text, line: text.split("\n").length - 1 };
}

// One show line with its lens word replaced. The line is split into words as
// the lexer splits it, each with the blank before it, so a keyword inside
// quotes does not start a clause. A clause runs from its keyword to the next.
function showWithLens(line: string, lens: string): string {
  const head = /^[ \t]*show/.exec(line)?.[0] ?? "";
  const words = line.slice(head.length).match(/[ \t]*(?:"[^"]*"?|[^ \t"]+)|[ \t]+$/g) ?? [];
  const bare = (k: number) => {
    const word = words[k];
    return word === undefined || /^[ \t]*"/.test(word) ? null : word.trim();
  };
  const startsClause = (k: number) => {
    const w = bare(k);
    return (
      w === "of" ||
      w === "from" ||
      w === "by" ||
      w === "where" ||
      (w === "at" && bare(k + 1) === "depth")
    );
  };
  const clauses: { keyword: string | null; text: string }[] = [];
  const first = bare(0) !== null && bare(0) !== "" && !startsClause(0) ? 1 : 0;
  words.slice(first).forEach((word, n) => {
    const last = clauses[clauses.length - 1];
    if (last === undefined || startsClause(first + n)) {
      clauses.push({ keyword: bare(first + n), text: word });
    } else last.text += word;
  });
  const takes = ({ keyword }: { keyword: string | null }) => {
    if (keyword === "from" || keyword === "by") return false;
    return keyword !== "of" || storyLenses.includes(lens);
  };
  return `${head} ${lens}${clauses
    .filter(takes)
    .map((clause) => clause.text)
    .join("")}`;
}

// A picture label is the lens, with -2 after it for a second show line.
export function lensOf(label: string): string {
  return label.replace(/-\d+$/, "");
}

const rank = { note: 1, warning: 2, error: 3 } as const;
const names = ["", "note", "warning", "error"] as const;

// The text of the editor with each diagnostic's span in a span of its
// severity, for the layer under the editor that draws the wavy lines. An empty
// span marks the character after it, or the one before at the end of a line,
// so that it can be seen.
export function markDiagnostics(text: string, diagnostics: readonly Diagnostic[]): string {
  const level = new Uint8Array(text.length + 1);
  for (const d of diagnostics) {
    let start = offsetOf(text, d.span.start);
    let end = offsetOf(text, d.span.end);
    if (end <= start) {
      if (start < text.length && text[start] !== "\n") end = start + 1;
      else if (start > 0 && text[start - 1] !== "\n") start -= 1;
      else end = start + 1;
    }
    for (let i = start; i < end; i++) level[i] = Math.max(level[i] ?? 0, rank[d.severity]);
  }
  let out = "";
  let i = 0;
  while (i < text.length) {
    const here = level[i] ?? 0;
    let j = i + 1;
    while (j < text.length && level[j] === here) j++;
    const part = escapeHtml(text.slice(i, j));
    out += here === 0 ? part : `<span class="${names[here]}">${part}</span>`;
    i = j;
  }
  // An empty last line still has a height in the textarea, and none in a <pre>.
  return `${out}\n`;
}

// The worst severity on each line, for the marks in the gutter.
export function lineSeverities(diagnostics: readonly Diagnostic[]): Map<number, string> {
  const worst = new Map<number, string>();
  for (const d of diagnostics) {
    const now = worst.get(d.span.start.line) as keyof typeof rank | undefined;
    if (!now || rank[d.severity] > rank[now]) worst.set(d.span.start.line, d.severity);
  }
  return worst;
}

// One line for the top of the check panel, as the command line counts.
export function summary(diagnostics: readonly Diagnostic[]): string {
  const count = (severity: Diagnostic["severity"]) =>
    diagnostics.filter((d) => d.severity === severity).length;
  const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;
  return [
    plural(count("error"), "error"),
    plural(count("warning"), "warning"),
    plural(count("note"), "note"),
  ].join(" · ");
}
