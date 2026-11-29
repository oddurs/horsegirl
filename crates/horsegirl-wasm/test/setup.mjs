// Installs the packed tarball of scripts/wasm-package into a scratch project
// under target/npm, as a user installs it, and finds the native command that
// the package must agree with byte for byte.
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const root = fileURLToPath(new URL("../../../", import.meta.url));
const npm = join(root, "target/npm");

export function sha256(text) {
  return createHash("sha256").update(text).digest("hex");
}

// The one tarball that scripts/wasm-package wrote.
function tarball() {
  const found = existsSync(npm) ? readdirSync(npm).filter((name) => name.endsWith(".tgz")) : [];
  if (found.length !== 1) {
    throw new Error(
      `expected one .tgz in ${npm}, found ${found.length}. Run scripts/wasm-package first.`,
    );
  }
  return join(npm, found[0]);
}

// A project that depends on the tarball and nothing else, named `name` so that
// two test files that run at once do not share one. Returns its directory.
export function consumer(name) {
  const dir = join(npm, name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "package.json"), '{"private":true,"type":"module"}\n');
  writeFileSync(join(dir, "api.mjs"), 'export * from "horsegirl";\n');
  execFileSync(
    "npm",
    [
      "install",
      "--offline",
      "--no-audit",
      "--no-fund",
      "--ignore-scripts",
      "--no-package-lock",
      tarball(),
    ],
    { cwd: dir, stdio: ["ignore", "ignore", "inherit"] },
  );
  return dir;
}

// The package, imported by its name from the scratch project.
export async function load(dir) {
  return import(pathToFileURL(join(dir, "api.mjs")).href);
}

// The native command. scripts/task builds it before the tests run.
const native = process.env.HORSEGIRL ?? join(root, "target/debug/horsegirl");

/** Runs the native command with `args` and returns its status and output. */
export function horsegirl(args, input) {
  if (!existsSync(native)) {
    throw new Error(
      `no native command at ${native}. Run cargo build -p horsegirl, or set HORSEGIRL.`,
    );
  }
  const run = spawnSync(native, args, { cwd: root, input, encoding: "utf8", maxBuffer: 64 << 20 });
  if (run.error) throw run.error;
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}
