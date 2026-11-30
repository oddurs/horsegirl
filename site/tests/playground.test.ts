import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import type { Diagnostic } from "horsegirl";
import {
  applyEdits,
  decodeHash,
  encodeSource,
  lensOf,
  lineSeverities,
  markDiagnostics,
  offsetOf,
  summary,
  withLens,
} from "../lib/playground.ts";

const root = join(import.meta.dirname, "..", "..");

function diagnostic(
  severity: Diagnostic["severity"],
  start: [number, number],
  end: [number, number],
): Diagnostic {
  return {
    code: "E0001",
    fix: null,
    message: "",
    severity,
    span: {
      start: { line: start[0], column: start[1] },
      end: { line: end[0], column: end[1] },
    },
  };
}

test("the hash gives back every corpus file byte for byte", () => {
  const sources = ["0001", "0208"].map((id) =>
    readFileSync(join(root, "corpus", "horse", `${id}.horse`), "utf8"),
  );
  sources.push('"Sensors: wind" -> Hub # 100% ünïcødé 🐎 & <tags>\n\ttab  \n');
  for (const source of sources) {
    const hash = encodeSource(source);
    assert.ok(/^#[A-Za-z0-9%\-_.!~*'()]*$/.test(hash), hash);
    assert.deepEqual(decodeHash(hash), { source });
  }
});

test("an empty hash holds no source and a broken one says so", () => {
  assert.equal(decodeHash(""), null);
  assert.equal(decodeHash("#"), null);
  const broken = decodeHash("#%E0%A4%A");
  assert.ok(broken && "error" in broken, JSON.stringify(broken));
});

test("a column counts Unicode scalar values, not UTF-16 units", () => {
  const text = "🐎 -> B\nC";
  assert.equal(offsetOf(text, { line: 1, column: 1 }), 0);
  assert.equal(offsetOf(text, { line: 1, column: 2 }), 2);
  assert.equal(offsetOf(text, { line: 2, column: 1 }), 8);
  assert.equal(offsetOf(text, { line: 1, column: 99 }), 7);
  assert.equal(offsetOf(text, { line: 9, column: 1 }), text.length);
});

test("a fix with several edits applies each at its own place", () => {
  const text = "Ordrs -> Paymnts\nshow sequence\n";
  const fixed = applyEdits(text, [
    { span: { start: { line: 1, column: 1 }, end: { line: 1, column: 6 } }, text: "Orders" },
    { span: { start: { line: 1, column: 10 }, end: { line: 1, column: 17 } }, text: "Payments" },
    { span: { start: { line: 2, column: 14 }, end: { line: 2, column: 14 } }, text: " of s" },
  ]);
  assert.equal(fixed, "Orders -> Payments\nshow sequence of s\n");
});

test("a lens replaces the lens of the first show line, or adds one", () => {
  assert.deepEqual(withLens("A -> B\nshow flow at depth 2\nshow flow\n", "lanes"), {
    text: "A -> B\nshow lanes at depth 2\nshow flow\n",
    line: 2,
  });
  const filtered = "show flow at depth 2 where owner is X";
  assert.equal(withLens(filtered, "sequence").text, "show sequence at depth 2 where owner is X");
  assert.equal(
    withLens("show sequence of S where owner is X at depth 2", "lanes").text,
    "show lanes of S where owner is X at depth 2",
  );
  assert.equal(
    withLens("show lanes of S at depth 2 where owner is X", "flow").text,
    "show flow at depth 2 where owner is X",
  );
  assert.equal(
    withLens('show sequence of "Login of user" where owner is "at depth of"', "flow").text,
    'show flow where owner is "at depth of"',
  );
  assert.equal(withLens("show rings from T at depth 1", "flow").text, "show flow at depth 1");
  assert.equal(withLens("  show", "flow").text, "  show flow");
  assert.deepEqual(withLens("A -> B\n\n", "sequence"), {
    text: "A -> B\n\nshow sequence\n",
    line: 3,
  });
  assert.deepEqual(withLens("", "flow"), { text: "show flow\n", line: 1 });
  assert.equal(withLens("shower -> B\n", "flow").line, 3);
  assert.equal(lensOf("sequence-2"), "sequence");
  assert.equal(lensOf("flow"), "flow");
});

test("the marks layer keeps the text and wraps each span in its severity", () => {
  const text = "A -> <B>\nC";
  const html = markDiagnostics(text, [
    diagnostic("warning", [1, 6], [1, 9]),
    diagnostic("error", [1, 7], [1, 8]),
    diagnostic("note", [2, 2], [2, 2]),
  ]);
  assert.equal(
    html,
    'A -&gt; <span class="warning">&lt;</span><span class="error">B</span><span class="warning">&gt;</span>\n<span class="note">C</span>\n',
  );
});

test("the gutter shows the worst severity of each line", () => {
  const worst = lineSeverities([
    diagnostic("note", [3, 1], [3, 2]),
    diagnostic("error", [3, 1], [3, 2]),
    diagnostic("warning", [3, 1], [3, 2]),
    diagnostic("warning", [1, 1], [1, 2]),
  ]);
  assert.equal(worst.get(3), "error");
  assert.equal(worst.get(1), "warning");
  assert.equal(worst.get(2), undefined);
  assert.equal(summary([]), "0 errors · 0 warnings · 0 notes");
  assert.equal(
    summary([diagnostic("error", [1, 1], [1, 1]), diagnostic("warning", [1, 1], [1, 1])]),
    "1 error · 1 warning · 0 notes",
  );
});
