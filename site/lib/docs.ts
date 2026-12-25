// Turns the Markdown files under docs/ into site pages. The files stay the only
// copy: a new file becomes a page with no other change. A link that names a
// missing page or heading throws, so the build fails.
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, posix, relative, sep } from "node:path";
import { Marked, type Token, type Tokens } from "marked";
import { basePath } from "./base.ts";
import { binaryPath } from "./gallery.ts";
import { escapeHtml, highlightHorsegirl } from "./highlight.ts";

// docs/concept is a prototype, not documentation.
const excluded = new Set(["concept"]);

export type Page = { slug: string; file: string; title: string; source: string };
export type RenderedPage = Page & { html: string };

export function slugify(text: string): string {
  return text
    .toLowerCase()
    .replace(/[^\p{L}\p{N} _-]/gu, "")
    .trim()
    .replaceAll(" ", "-");
}

// Gives each heading of one page a unique id, in document order.
function idMaker() {
  const used = new Map<string, number>();
  return (text: string): string => {
    const base = slugify(text);
    const count = used.get(base) ?? 0;
    used.set(base, count + 1);
    return count === 0 ? base : `${base}-${count}`;
  };
}

function plain(tokens: Token[]): string {
  return tokens
    .map((t) => ("tokens" in t && t.tokens ? plain(t.tokens) : "text" in t ? t.text : ""))
    .join("");
}

function headings(tokens: Token[]): string[] {
  const make = idMaker();
  const ids: string[] = [];
  new Marked().walkTokens(tokens, (t) => {
    if (t.type === "heading") ids.push(make(plain((t as Tokens.Heading).tokens)));
  });
  return ids;
}

// "guide/roadmap-intro.md" becomes "Roadmap intro".
function titleFromFile(file: string): string {
  const name = (file.split("/").pop() ?? file).replace(/\.md$/, "").replaceAll(/[-_]+/g, " ");
  return name.charAt(0).toUpperCase() + name.slice(1);
}

function markdownFiles(dir: string): string[] {
  const found: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!excluded.has(entry.name)) found.push(...markdownFiles(join(dir, entry.name)));
    } else if (entry.name.endsWith(".md")) {
      found.push(join(dir, entry.name));
    }
  }
  return found;
}

export function loadPages(docsDir = join(process.cwd(), "..", "docs")): Page[] {
  return markdownFiles(docsDir)
    .map((path) => relative(docsDir, path).split(sep).join("/"))
    .sort()
    .map((file) => {
      const text = readFileSync(join(docsDir, file), "utf8");
      const first = new Marked()
        .lexer(text)
        .find((t): t is Tokens.Heading => t.type === "heading" && t.depth === 1);
      // A page needs one level-one heading. A file that has none gets one from
      // its name, so a file that another tool reads as is (the roadmap header)
      // stays unchanged on disk.
      const title = first ? plain(first.tokens) : titleFromFile(file);
      return {
        slug: file.replace(/\.md$/, ""),
        file,
        title,
        source: first ? text : `# ${title}\n\n${text}`,
      };
    });
}

// A block fenced as "horsegirl draw" is drawn by the binary of the same commit
// and the picture follows the block. A block that does not draw throws, so the
// build fails. A plain "horsegirl" block is a fragment and is not drawn.
function drawExample(binary: string, source: string, file: string): string {
  try {
    return execFileSync(binary, ["draw", "-o", "-", "-"], {
      encoding: "utf8",
      input: source,
      stdio: ["pipe", "pipe", "pipe"],
    });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`${file}: an example block does not draw.\n${source}\n${detail}`);
  }
}

export function renderPages(pages: Page[], binary?: string): RenderedPage[] {
  const lexed = new Map(pages.map((p) => [p.file, new Marked().lexer(p.source)]));
  const anchors = new Map(pages.map((p) => [p.file, new Set(headings(lexed.get(p.file) ?? []))]));
  const errors: string[] = [];

  const rendered = pages.map((page) => {
    const makeId = idMaker();
    const marked = new Marked({
      renderer: {
        heading({ tokens, depth }) {
          const id = makeId(plain(tokens));
          const text = this.parser.parseInline(tokens);
          return `<h${depth} id="${id}">${text} <a class="anchor" href="#${id}" aria-label="Link to this heading">#</a></h${depth}>\n`;
        },
        code({ text, lang }) {
          const [language, ...flags] = (lang ?? "").split(/\s+/);
          const picture = flags.includes("draw")
            ? `<figure class="picture hg-brand">${drawExample(binary ?? binaryPath(), text, page.file)}</figure>\n`
            : "";
          const body =
            language === "horsegirl" || language === "horse"
              ? highlightHorsegirl(text)
              : escapeHtml(text);
          // A long line scrolls inside the block, so the block takes keyboard focus.
          return `<pre tabindex="0"><code${language ? ` class="language-${escapeHtml(language ?? "")}"` : ""}>${body}\n</code></pre>\n${picture}`;
        },
        link({ href, title, tokens }) {
          const target = resolveLink(page, href);
          const attr = title ? ` title="${escapeHtml(title)}"` : "";
          return `<a href="${escapeHtml(target)}"${attr}>${this.parser.parseInline(tokens)}</a>`;
        },
      },
    });
    // A wide table scrolls inside its box, as a code block does, so the box
    // takes keyboard focus and the page keeps the width of a phone.
    const html = marked
      .parser(lexed.get(page.file) ?? [])
      .replaceAll("<table>", '<div class="table" tabindex="0"><table>')
      .replaceAll("</table>", "</table></div>");
    return { ...page, html };
  });

  function resolveLink(page: Page, href: string): string {
    if (/^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith("//")) return href;
    const [path = "", anchor] = href.split("#", 2);
    let file = page.file;
    if (path !== "") {
      file = posix.normalize(posix.join(dirname(page.file), path));
      if (!anchors.has(file)) {
        errors.push(
          `${page.file}: link to "${href}" names no page. Pages: docs/*.md except docs/concept.`,
        );
        return href;
      }
    }
    if (anchor !== undefined && !anchors.get(file)?.has(anchor)) {
      errors.push(`${page.file}: link to "${href}" names no heading "${anchor}" in ${file}.`);
    }
    const slug = file.replace(/\.md$/, "");
    return `${basePath}/docs/${slug}/${anchor === undefined ? "" : `#${anchor}`}`;
  }

  if (errors.length > 0) throw new Error(`Broken links in docs:\n  ${errors.join("\n  ")}`);
  return rendered;
}

// The index groups the pages by what a reader wants to do. A file that no group
// names still shows, in the last group, so a new page is never hidden.
const groups: [string, [string, string][]][] = [
  [
    "Write a diagram",
    [
      ["quickstart", "Install, write a first file and draw it."],
      ["reference", "Every part of the language and every command."],
      ["lenses", "What each lens shows and what it needs."],
      ["theme", "Change the colours and the type of a picture."],
      ["diagnostics", "Each error, warning and note, with its fix."],
    ],
  ],
  [
    "Use it with an agent or in CI",
    [
      ["mcp", "Give an agent the tools of horsegirl over MCP."],
      ["action", "Check and draw every file of a repository on GitHub."],
    ],
  ],
  [
    "Work on horsegirl",
    [
      ["design", "What horsegirl is and the decisions already made."],
      ["conventions", "How the code and the documents are written."],
      ["roadmap-intro", "How the roadmap and the backlog work."],
    ],
  ],
];

export type Entry = Page & { about: string };

export function groupPages(pages: Page[]): { title: string; pages: Entry[] }[] {
  const bySlug = new Map(pages.map((page) => [page.slug, page]));
  const found = groups.map(([title, members]) => ({
    title,
    pages: members.flatMap(([slug, about]) => {
      const page = bySlug.get(slug);
      bySlug.delete(slug);
      return page ? [{ ...page, about }] : [];
    }),
  }));
  found.push({ title: "More", pages: [...bySlug.values()].map((p) => ({ ...p, about: "" })) });
  return found.filter((group) => group.pages.length > 0);
}
