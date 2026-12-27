import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { check, type Diagnostic, init } from "horsegirl";
import { examples } from "../lib/examples.ts";
import {
  addLine,
  applyEdits,
  decodeHash,
  encodeSource,
  lensFix,
  lensOf,
  lineSeverities,
  markDiagnostics,
  nameInSource,
  namesOf,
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
  // Rings keeps a thing and drops a story. The lens of the line says what
  // its name is, whatever the keyword, so `by T` of rings is a thing too.
  assert.equal(withLens("show flow at depth 1", "rings").text, "show rings at depth 1");
  assert.equal(
    withLens("show sequence of S where t is x", "rings").text,
    "show rings where t is x",
  );
  assert.equal(withLens("show rings by T", "rings").text, "show rings by T");
  assert.equal(withLens("show rings of T", "rings").text, "show rings of T");
  assert.equal(withLens("show seams by team", "rings").text, "show rings");
  assert.equal(
    withLens("show rings from T where t is x", "rings").text,
    "show rings from T where t is x",
  );
  assert.equal(withLens("show rings from T", "lanes").text, "show lanes");
  // Seams keeps a key, written with any keyword, and drops a thing.
  assert.equal(withLens("show rings from T where t is x", "seams").text, "show seams where t is x");
  assert.equal(withLens("show seams of owner", "seams").text, "show seams of owner");
  assert.equal(withLens("show seams from team", "seams").text, "show seams from team");
  assert.equal(withLens("show lanes of S", "seams").text, "show seams");
  assert.equal(withLens("show seams by team", "seams").text, "show seams by team");
  assert.equal(withLens("show seams by team at depth 2", "flow").text, "show flow at depth 2");
  // Matrix takes no argument and keeps every other clause.
  assert.equal(
    withLens("show seams by team where owner is Apps", "matrix").text,
    "show matrix where owner is Apps",
  );
  assert.equal(withLens("show matrix", "flow").text, "show flow");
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
      `show flow where team is "Pay by card"`,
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

test("a lens skips a fact or a link that starts with show", () => {
  const story = "show sequence of S\nstory S { Theatre -> Bar }";
  assert.deepEqual(withLens(`Theatre {\n  show time: 8pm\n}\nTheatre -> Bar\n${story}`, "lanes"), {
    text: `Theatre {\n  show time: 8pm\n}\nTheatre -> Bar\nshow lanes of S\nstory S { Theatre -> Bar }`,
    line: 5,
  });
  assert.deepEqual(withLens("show room -> Lobby", "flow"), {
    text: "show room -> Lobby\n\nshow flow\n",
    line: 3,
  });
  assert.equal(withLens("show and tell -> Class", "sequence").line, 3);
  assert.equal(withLens("show { kind: hall }", "lanes").line, 3);
  assert.equal(withLens("show a -x b", "lanes").line, 3);
  // A show line inside braces is no show line of the file.
  assert.equal(withLens("A {\n  show flow\n}", "lanes").line, 5);
  // The words `show <lens> of` make a show line whatever follows.
  assert.equal(withLens("show sequence of A, B", "lanes").line, 1);
});

test("a lens reads a quote inside a word as the core does", () => {
  // `5"2` is one word: a quote starts a quoted name only at the start of a word.
  assert.equal(
    withLens('show sequence of 5"2  where "team" is a"b"', "flow").text,
    'show flow  where "team" is a"b"',
  );
  // With the `of` clause gone the name needs quotes, and a name with a quote cannot have them.
  assert.deepEqual(withLens('show sequence of S where team is 5"2 by card', "flow"), {
    text: null,
    line: 1,
  });
  assert.equal(
    withLens('show sequence of S where team is 5"2 by card', "lanes").text,
    'show lanes of S where team is 5"2 by card',
  );
});

test("a quoted name holds one space between its words, as the core reads it", () => {
  for (const b of ["  ", "\t", "\u00a0", " \u3000 "]) {
    assert.equal(
      withLens(`show sequence of S where team is Pay${b}by card`, "flow").text,
      'show flow where team is "Pay by card"',
    );
  }
});

test("each lens keeps the errors of the source as the core counts them", async () => {
  await init();
  const errors = (text: string) => check(text).filter((d) => d.severity === "error").length;
  const things = (value: string) =>
    `story S { A -> B }\nA { team: ${value} }\nB { team: ${value} }\n`;
  const sources = [
    `${things("Pay by card")}show sequence of S where team is Pay  by card`,
    `${things("Pay by card")}show sequence of S where team is Pay\u00a0by card`,
    `${things("Pay by card")}show lanes of S where team is Pay by card at depth 2`,
    `${things('5"2 by card')}show sequence of S where team is 5"2 by card`,
    "Theatre {\n  show time: 8pm\n}\nTheatre -> Bar\nshow sequence of S\nstory S { Theatre -> Bar }",
  ];
  for (const source of sources) {
    assert.equal(errors(source), 0, source);
    for (const lens of ["flow", "sequence", "lanes"]) {
      const { text } = withLens(source, lens);
      if (text !== null) assert.equal(errors(text), 0, `${lens}: ${text}`);
    }
  }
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

// The Rings tab adds a centre when the line names none, and never replaces
// a name that the writer typed.
test("the rings tab adds the busiest thing and keeps a typed name", async () => {
  await init();
  const pick = (source: string) => {
    const { text, line } = withLens(source, "rings");
    assert.ok(text !== null);
    const fix = lensFix(text, check(text), line);
    return { text: fix ? applyEdits(text, fix.edits) : text, focus: fix?.focus ?? null };
  };
  const typed = pick("Foo -> Bar\nshow rings from Fo\n");
  assert.equal(typed.text, "Foo -> Bar\nshow rings from Fo\n");
  assert.equal(typed.focus, null);
  const added = pick("Foo -> Bar\nBar -> Baz\nshow flow\n");
  assert.equal(added.text, "Foo -> Bar\nBar -> Baz\nshow rings from Bar\n");
  // `at` is where the name starts, so the page can select it.
  assert.deepEqual(added.focus, { name: "Bar", at: added.text.lastIndexOf("from Bar") + 5 });
});

// The Seams tab applies no fix: a line with no `by` groups by owner, and the
// fix of E0309 replaces a key that the writer typed.
test("the seams tab keeps a typed key and takes no fix", async () => {
  await init();
  const key = "A -> B\nA { owner: X }\nB { owner: Y }\nshow seams by ownr\n";
  const { text, line } = withLens(key, "seams");
  assert.equal(text, key);
  assert.ok(text !== null);
  const found = check(text);
  assert.ok(found.some((d) => d.code === "E0309" && d.fix !== null));
  assert.equal(lensFix(text, found, line), null);
});

test("every example and every line it offers has no error and no warning", async () => {
  await init();
  const shop = readFileSync(join(root, "examples", "checkout.horse"), "utf8");
  for (const { name, source, tries } of examples(shop)) {
    let text = source;
    for (const line of tries) {
      text = addLine(text, line);
      const found = check(text).filter((d) => d.severity !== "note");
      assert.deepEqual(found, [], `${name}, after ${line}`);
    }
  }
});

test("a name is quoted only when a bare name would say something else", () => {
  assert.equal(nameInSource("booking app"), "booking app");
  for (const name of ["a: b", "a, b", "x -> y", "ride?", "a -x b", "story time"]) {
    assert.equal(nameInSource(name), `"${name}"`);
  }
  assert.equal(nameInSource('5"2, tall'), null);
});

test("the names of a flow picture come from the places that its SVG holds", () => {
  const svg =
    "<metadata>\nnode 0 18 a &amp; b\nnode 1 18 c\nlink 1 0 - - - a &amp; b -&gt; c\n</metadata>";
  assert.deepEqual(namesOf(svg), ["a & b", "c"]);
});
