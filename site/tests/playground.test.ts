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
    assert.ok(/^#src=[A-Za-z0-9%\-_.!~*'()]*$/.test(hash), hash);
    assert.deepEqual(decodeHash(hash), { source });
  }
});

test("an empty hash or a link in the page holds no source, and a broken one says so", () => {
  assert.equal(decodeHash(""), null);
  assert.equal(decodeHash("#"), null);
  assert.equal(decodeHash("#main"), null);
  assert.deepEqual(decodeHash("#src="), { source: "" });
  const broken = decodeHash("#src=%E0%A4%A");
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
  // A keyword of a clause kind that the line has had is a word of the name.
  assert.equal(
    withLens("show sequence of S where team is Pay by card", "flow").text,
    'show flow where team is "Pay by card"',
  );
  assert.equal(
    withLens("show lanes of S where team is Pay by card  ", "sequence").text,
    "show sequence of S where team is Pay by card  ",
  );
  assert.equal(
    withLens("show lanes of S where Paid by is card", "flow").text,
    'show flow where "Paid by" is card',
  );
  assert.equal(withLens("show sequence of Pay by card", "lanes").text, "show lanes of Pay by card");
  assert.equal(withLens("show sequence of go by car", "lanes").text, "show lanes of go by car");
  // The first word of a name or a value never starts a clause.
  assert.equal(
    withLens("show flow where team is from here", "lanes").text,
    "show lanes where team is from here",
  );
  assert.equal(withLens("show sequence of by", "lanes").text, "show lanes of by");
  // The core reads every Unicode blank as a space, so the playground does too.
  for (const b of [" ", "　", "﻿", "\u0085"]) {
    assert.equal(
      withLens(`show sequence of S${b}where team is x`, "flow").text,
      `show flow${b}where team is x`,
    );
    assert.equal(
      withLens(`show flow${b}where team is x`, "lanes").text,
      `show lanes${b}where team is x`,
    );
    assert.equal(
      withLens(`show sequence of S at${b}depth 2`, "flow").text,
      `show flow at${b}depth 2`,
    );
    assert.equal(
      withLens(`show sequence of S where team is Pay${b}by card`, "flow").text,
      `show flow where team is "Pay${b}by card"`,
    );
    assert.deepEqual(withLens(`A -> B\n${b}show${b}sequence of S`, "flow"), {
      text: `A -> B\n${b}show flow`,
      line: 2,
    });
  }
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
