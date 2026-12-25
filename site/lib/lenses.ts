// The home page shows one file through several lenses. The build draws each
// picture with the binary of the same commit, from the reference file with only
// its `show` line changed, so a picture cannot drift from the program.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { draw, root } from "./gallery.ts";

export type Lens = {
  // The words after `show` in the file.
  show: string;
  // The question the lens answers, as docs/lenses.md words it.
  question: string;
  // True when the latest release draws this lens.
  released: boolean;
};

// `weight` is absent: it sizes boxes by numbers, and the file states none.
export const lenses: readonly Lens[] = [
  { show: "flow", question: "What depends on what?", released: true },
  { show: "sequence of checkout", question: "Who calls whom, in what order?", released: true },
  { show: "lanes of checkout", question: "Where are the handoffs between owners?", released: true },
  { show: "matrix", question: "Every link, with no line to cross.", released: false },
  {
    show: "rings from API gateway",
    question: "How far does a failure spread from one thing?",
    released: false,
  },
  { show: "seams", question: "Where do owners depend on each other?", released: false },
  { show: "storyline of checkout", question: "Who works with whom, and when?", released: false },
];

export type Drawn = Lens & { svg: string };

// The file without its `show` lines: the facts that every lens reads.
export function facts(source: string): string {
  return source
    .split("\n")
    .filter((line) => !line.startsWith("show "))
    .join("\n")
    .trimEnd();
}

function inScratch<T>(name: string, text: string, use: (file: string) => T): T {
  const dir = mkdtempSync(join(tmpdir(), "lens-"));
  try {
    const file = join(dir, name);
    writeFileSync(file, text);
    return use(file);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

export function drawLenses(binary: string): { facts: string; drawn: Drawn[] } {
  const source = facts(readFileSync(join(root, "examples", "checkout.horse"), "utf8"));
  const drawn = lenses.map((lens) => ({
    ...lens,
    svg: inScratch(
      "checkout.horse",
      `${source}\nshow ${lens.show}\n`,
      (file) => draw(binary, file).svg,
    ),
  }));
  return { facts: source, drawn };
}

// A file with two mistakes: one line with two arrows, and a link that breaks
// the rule above it. The page shows what `check` says about it.
export const broken = `Web app -> API gateway
API gateway -> Orders -> Postgres
Web app -x Orders
Web app -> Orders
`;

export function checkBroken(binary: string): string {
  return inScratch("shop.horse", broken, (file) => {
    const run = spawnSync(binary, ["check", "shop.horse"], {
      cwd: join(file, ".."),
      encoding: "utf8",
    });
    if (run.status !== 1) throw new Error(`lenses: check gave ${run.status}, not 1: ${run.stderr}`);
    return `${run.stdout}${run.stderr}`.trimEnd();
  });
}
