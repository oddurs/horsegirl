import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { groupPages, loadPages, renderPages } from "../lib/docs.ts";
import { binaryPath, root } from "../lib/gallery.ts";
import { highlightHorsegirl } from "../lib/highlight.ts";

function tree(files: Record<string, string>): string {
  const dir = mkdtempSync(join(tmpdir(), "docs-"));
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(join(dir, name, ".."), { recursive: true });
    writeFileSync(join(dir, name), text);
  }
  return dir;
}

test("a new Markdown file becomes a page, and docs/concept is skipped", () => {
  const dir = tree({
    "a.md": "# Alpha\n",
    "guide/b.md": "# Beta\n",
    "concept/c.md": "# Prototype\n",
  });
  assert.deepEqual(
    loadPages(dir).map((p) => [p.slug, p.title]),
    [
      ["a", "Alpha"],
      ["guide/b", "Beta"],
    ],
  );
  writeFileSync(join(dir, "d.md"), "# Delta\n");
  assert.deepEqual(
    loadPages(dir).map((p) => p.slug),
    ["a", "d", "guide/b"],
  );
});

test("a page without a level-one heading gets one from its file name", () => {
  const pages = renderPages(
    loadPages(tree({ "roadmap-intro.md": "Text.\n\n## Part\n", "b.md": "# Beta\n" })),
  );
  const intro = pages.find((p) => p.slug === "roadmap-intro");
  assert.equal(intro?.title, "Roadmap intro");
  assert.equal((intro?.html.match(/<h1 /g) ?? []).length, 1);
  assert.match(intro?.html ?? "", /<h1 id="roadmap-intro">Roadmap intro /);
  assert.equal((pages.find((p) => p.slug === "b")?.html.match(/<h1 /g) ?? []).length, 1);
});

test("headings get anchors, and a duplicate heading gets a suffix", () => {
  const [page] = renderPages(loadPages(tree({ "a.md": "# Same\n\n## Same\n" })));
  assert.match(page?.html ?? "", /<h1 id="same">/);
  assert.match(page?.html ?? "", /<h2 id="same-1">/);
});

test("links between pages resolve under the base path", () => {
  const pages = renderPages(
    loadPages(
      tree({ "a.md": "# A\n\n[b](guide/b.md#beta)\n", "guide/b.md": "# Beta\n[a](../a.md)\n" }),
    ),
  );
  assert.match(pages[0]?.html ?? "", /href="\/horsegirl\/docs\/guide\/b\/#beta"/);
  assert.match(pages[1]?.html ?? "", /href="\/horsegirl\/docs\/a\/"/);
});

test("a link to a missing page fails", () => {
  const pages = loadPages(tree({ "a.md": "# A\n\n[x](missing.md)\n" }));
  assert.throws(() => renderPages(pages), /a\.md: link to "missing\.md" names no page/);
});

test("a link to a missing heading fails", () => {
  const pages = loadPages(tree({ "a.md": "# A\n\n[x](#nowhere)\n" }));
  assert.throws(() => renderPages(pages), /names no heading "nowhere"/);
});

test("horsegirl code is highlighted and escaped", () => {
  const html = highlightHorsegirl("A -> B: <go>\nA -x C\nshow flow");
  assert.match(html, /<span class="hg-arrow">-&gt;<\/span>/);
  assert.match(html, /<span class="hg-arrow">-x<\/span>/);
  assert.match(html, /<span class="hg-keyword">show<\/span>/);
  assert.ok(html.includes("&lt;go&gt;"));
});

test("a code block takes keyboard focus, so a keyboard user can scroll it", () => {
  const [page] = renderPages(loadPages(tree({ "a.md": "# A\n\n```horsegirl\nA -> B\n```\n" })));
  assert.match(page?.html ?? "", /<pre tabindex="0"><code class="language-horsegirl">/);
});

// A stand-in for the horsegirl binary: it reads the source on standard input.
function stub(body: string): string {
  const path = join(mkdtempSync(join(tmpdir(), "docs-bin-")), "horsegirl");
  writeFileSync(path, `#!/bin/sh\n${body}\n`);
  chmodSync(path, 0o755);
  return path;
}

test("a draw block is followed by the picture the binary prints", () => {
  const pages = loadPages(
    tree({ "a.md": "# A\n\n```horsegirl draw\nA -> B\n```\n\n```horsegirl\nA\n```\n" }),
  );
  const [page] = renderPages(pages, stub('echo "<svg>$(cat)</svg>"'));
  assert.equal((page?.html.match(/<figure class="picture hg-brand">/g) ?? []).length, 1);
  assert.match(page?.html ?? "", /<svg>A -> B<\/svg>/);
  assert.match(page?.html ?? "", /<code class="language-horsegirl">/);
});

test("a draw block that does not draw fails the build", () => {
  const pages = loadPages(tree({ "a.md": "# A\n\n```horsegirl draw\nshow flow\n```\n" }));
  assert.throws(
    () => renderPages(pages, stub("cat >/dev/null; echo E0301 no link >&2; exit 1")),
    /a\.md: an example block does not draw[\s\S]*E0301/,
  );
});

test("docs/lenses.md draws an example for each lens with the real binary", () => {
  const pages = renderPages(loadPages(join(root, "docs")), binaryPath());
  const page = pages.find((p) => p.slug === "lenses");
  for (const lens of [
    "flow",
    "sequence",
    "lanes",
    "matrix",
    "rings",
    "seams",
    "weight",
    "storyline",
  ]) {
    const start = page?.html.indexOf(`<h2 id="${lens}">`) ?? -1;
    assert.ok(start >= 0, `no section for ${lens}`);
    const next = page?.html.indexOf("<h2 ", start + 1) ?? -1;
    const section = page?.html.slice(start, next < 0 ? undefined : next) ?? "";
    assert.match(section, /<figure class="picture hg-brand"><svg /, `${lens} has no drawn example`);
  }
  assert.match(page?.html ?? "", /<h2 id="which-lens">/);
});

test("the index groups every page of docs/, each with a line about it", () => {
  const pages = loadPages(join(root, "docs"));
  const groups = groupPages(pages);
  assert.equal(groups.flatMap((g) => g.pages).length, pages.length);
  for (const page of groups.flatMap((g) => g.pages)) assert.ok(page.about, page.slug);
});

test("a page that no group names still shows on the index", () => {
  const page = { slug: "new", file: "new.md", title: "New", source: "" };
  assert.deepEqual(groupPages([page]), [{ title: "More", pages: [{ ...page, about: "" }] }]);
});
