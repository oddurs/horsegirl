// Finds and starts headless Chrome for the checks that load the exported site,
// and speaks the DevTools protocol to it. check-a11y, check-playground and
// check-lighthouse share it.
import { spawn } from "node:child_process";
import { accessSync, constants, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";

// accessSync throws when the file is missing or not executable; both mean "not here".
function executable(path) {
  try {
    accessSync(path, constants.X_OK);
    return true;
  } catch {
    return false;
  }
}

function findChrome() {
  if (process.env.CHROME) return process.env.CHROME;
  const names = ["google-chrome-stable", "google-chrome", "chromium", "chromium-browser"];
  for (const dir of (process.env.PATH ?? "").split(delimiter)) {
    const found = names.map((name) => join(dir, name)).find(executable);
    if (found) return found;
  }
  return null;
}

// Returns the path to Chrome. Without Chrome the check exits: with an error in
// CI, and with a skip note elsewhere. scripts/task makes the same choice for
// every optional tool.
export function requireChrome(check) {
  const chrome = findChrome();
  if (chrome) return chrome;
  if (process.env.CI) {
    console.error(`${check}: Chrome is required in CI; set CHROME to its path`);
    process.exit(1);
  }
  console.error(`${check}: Chrome not found; skipped (CI runs this check)`);
  process.exit(0);
}

// Starts Chrome with a fresh profile. `ready` gives the DevTools port.
export function launch(chrome, prefix) {
  const profile = mkdtempSync(join(tmpdir(), `${prefix}-`));
  // --no-sandbox: the runner's AppArmor policy blocks Chrome's sandbox, and the
  // browser loads only pages this build wrote.
  const proc = spawn(chrome, [
    "--headless=new",
    "--no-sandbox",
    "--disable-gpu",
    "--no-first-run",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    "about:blank",
  ]);
  const ready = new Promise((done, fail) => {
    let log = "";
    proc.stderr.on("data", (chunk) => {
      log += chunk;
      const found = log.match(/DevTools listening on (ws:\/\/\S+)/);
      if (found) done(Number(new URL(found[1]).port));
    });
    proc.on("exit", (code) => fail(new Error(`Chrome exited with ${code}:\n${log}`)));
  });
  const exited = new Promise((done) => proc.once("exit", done));
  // Chrome writes to its profile until it exits, so the profile goes after.
  // Its helper processes can still write for a moment after the main process
  // exits, and a file that appears during the delete gives ENOTEMPTY, so the
  // delete retries.
  const stop = async () => {
    if (proc.exitCode === null && proc.signalCode === null) {
      proc.kill();
      await exited;
    }
    rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
  };
  return { ready, stop };
}

// A DevTools protocol session over Node's own WebSocket: `send` calls a
// method, `once` waits for an event.
export function connect(url) {
  const socket = new WebSocket(url);
  const pending = new Map();
  const listeners = new Map();
  let next = 0;
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    if (message.id !== undefined) {
      const { done, fail } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) fail(new Error(message.error.message));
      else done(message.result);
    } else {
      listeners.get(message.method)?.(message.params);
    }
  });
  const send = (method, params = {}) =>
    new Promise((done, fail) => {
      const id = next++;
      pending.set(id, { done, fail });
      socket.send(JSON.stringify({ id, method, params }));
    });
  const once = (method, ms) =>
    new Promise((done, fail) => {
      const timer = setTimeout(() => fail(new Error(`no ${method} in ${ms} ms`)), ms);
      listeners.set(method, (params) => {
        clearTimeout(timer);
        listeners.delete(method);
        done(params);
      });
    });
  const open = new Promise((done, fail) => {
    socket.addEventListener("open", done);
    socket.addEventListener("error", () => fail(new Error(`cannot connect to ${url}`)));
  });
  return { open, send, once, close: () => socket.close() };
}

export async function evaluate(cdp, expression) {
  const { result, exceptionDetails } = await cdp.send("Runtime.evaluate", {
    expression,
    awaitPromise: true,
    returnByValue: true,
  });
  if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? expression);
  return result.value;
}
