"use client";

import { check, type Diagnostic, forget, init, type Picture, redraw } from "horsegirl";
import {
  type ChangeEvent,
  type KeyboardEvent,
  memo,
  type UIEvent,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { examples } from "../lib/examples.ts";
import { highlightHorsegirl } from "../lib/highlight.ts";
import {
  addLine,
  applyEdits,
  decodeHash,
  encodeSource,
  lenses,
  lensFix,
  lensOf,
  lineSeverities,
  markDiagnostics,
  nameInSource,
  namesOf,
  offsetOf,
  readBackOf,
  summary,
  type ThemeName,
  themes,
  withLens,
} from "../lib/playground.ts";
import { Button, SegmentedControl, Select, Text } from "../system";
import styles from "./playground.module.css";

// `core` is when the call to the core started and ended, on the clock of
// performance.now().
type Drawing = {
  pictures: Picture[];
  diagnostics: Diagnostic[];
  failure: string | null;
  core: { start: number; end: number };
};

const none: Diagnostic[] = [];

// The name of the measure from an input event to the new SVG in the page.
// scripts/check-playground.mjs reads it; it holds the typing budget.
const measure = "playground:draw";
// The steps of that measure, so that a CI log profiles each keystroke: the
// input event and React up to the call of the core, the call of the core
// (draw() in WebAssembly and its JSON answer), and the React commit with the
// SVG swap. They cost three performance.measure calls a keystroke.
const steps = {
  input: "playground:input",
  core: "playground:core",
  commit: "playground:commit",
} as const;

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

// A key press changes one line, so each line keeps its highlighted markup until
// its text changes. A drawing of a long source then spends its time in the core.
const Line = memo(function Line({ text }: { text: string }) {
  // biome-ignore lint/security/noDangerouslySetInnerHtml: highlightHorsegirl escapes every character of the source.
  return <span dangerouslySetInnerHTML={{ __html: `${highlightHorsegirl(text)}\n` }} />;
});

// The line numbers, each in the colour of the worst diagnostic on its line.
// `worst` lists them as `line:severity`, separated by commas.
const Gutter = memo(function Gutter({ count, worst }: { count: number; worst: string }) {
  const marked = new Map(
    worst
      .split(",")
      .filter(Boolean)
      .map((entry) => {
        const [line, severity] = entry.split(":");
        return [Number(line), severity as string];
      }),
  );
  return Array.from({ length: count }, (_, i) => {
    const severity = marked.get(i + 1);
    return (
      // biome-ignore lint/suspicious/noArrayIndexKey: a line number is the identity of its row.
      <span key={i} className={severity ? styles[severity] : undefined}>
        {i + 1}
        {"\n"}
      </span>
    );
  });
});

// The editor is a textarea over two layers it keeps in step: the highlighted
// source, and the same text with a wavy line under each diagnostic. The
// textarea keeps everything a person and a screen reader expect of a text field.
export function Playground({ shop }: { shop: string }) {
  const starts = useMemo(() => examples(shop), [shop]);
  const [source, setSource] = useState((starts[0] as (typeof starts)[number]).source);
  // The example the source came from, for its lines to try.
  const [start, setStart] = useState(0);
  // The sources before the last buttons, for Undo. Typing drops them, because
  // the field has its own undo.
  const [history, setHistory] = useState<string[]>([]);
  // The box of the flow picture that waits for a second one.
  const [picked, setPicked] = useState<string | null>(null);
  const canvas = useRef<HTMLElement>(null);
  const [theme, setTheme] = useState<ThemeName>("plain");
  // Counts the presses of the re-layout button, so that each one draws again.
  const [layout, setLayout] = useState(0);
  const [ready, setReady] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);
  // A sentence under the editor: an address it cannot read, or a call that failed.
  const [notice, setNotice] = useState<string | null>(null);
  const [readBack, setReadBack] = useState("");
  const editor = useRef<HTMLTextAreaElement>(null);
  const layers = useRef<HTMLDivElement>(null);
  const gutter = useRef<HTMLPreElement>(null);
  // When the input that the next drawing answers happened, on the clock of
  // performance.now().
  const inputAt = useRef<number | null>(null);
  // The address gets the source only after an edit, so a plain visit keeps a
  // clean address.
  const edited = useRef(false);
  // Tab indents only after a key press in the editor, and Escape stops it. A
  // keyboard user who tabs through the page passes the editor, and one who
  // types in it leaves with Escape and then Tab.
  const indents = useRef(false);

  useEffect(() => {
    // The module outlives the page, so a visit that comes back would draw from
    // the places of the visit before.
    forget();
    const load = () => {
      const decoded = decodeHash(window.location.hash);
      if (decoded === null) return;
      if ("error" in decoded) {
        setNotice(decoded.error);
        return;
      }
      setNotice(null);
      // Another file starts from no places.
      forget();
      // A shared source is no example, so none shows as chosen.
      setStart(-1);
      setHistory([]);
      setPicked(null);
      setSource(decoded.source);
    };
    load();
    window.addEventListener("hashchange", load);
    // The bundler emits horsegirl.wasm beside the script and gives init() its address.
    init().then(
      () => setReady(true),
      (error: unknown) => setLoadError(message(error)),
    );
    return () => window.removeEventListener("hashchange", load);
  }, []);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a press of Re-layout forgets the places and counts `layout` up, so that the same source draws again.
  const drawing = useMemo<Drawing | null>(() => {
    if (!ready) return null;
    const start = performance.now();
    try {
      const drawn = redraw(source, { title: "playground", theme });
      return { ...drawn, failure: null, core: { start, end: performance.now() } };
    } catch (error) {
      const core = { start, end: performance.now() };
      return { pictures: [], diagnostics: [], failure: message(error), core };
    }
  }, [ready, source, theme, layout]);

  // In a flow picture each box is a button: one and then another adds a link.
  // The SVG names no box, so a box takes the label that lies inside it.
  useLayoutEffect(() => {
    const root = canvas.current;
    const flow = drawing?.pictures.findIndex((p) => lensOf(p.label) === "flow") ?? -1;
    if (!root || !drawing || flow < 0) return;
    const svg = root.querySelectorAll("svg.horsegirl")[flow];
    if (!svg) return;
    svg.setAttribute("role", "group");
    const names = new Map(
      namesOf(drawing.pictures[flow]?.svg ?? "").map((n) => [n.replace(/\s/g, ""), n]),
    );
    const labels = [...svg.querySelectorAll("text.label")].map((t) => ({
      text: t.textContent ?? "",
      x: Number(t.getAttribute("x")),
      y: Number(t.getAttribute("y")),
    }));
    for (const rect of svg.querySelectorAll("rect.thing")) {
      const at = (key: string) => Number(rect.getAttribute(key));
      const inside = labels
        .filter((l) => l.x > at("x") && l.x < at("x") + at("width"))
        .filter((l) => l.y > at("y") && l.y < at("y") + at("height"));
      const name = names.get(inside.map((l) => l.text.replace(/\s/g, "")).join(""));
      if (name === undefined) continue;
      rect.setAttribute("data-name", name);
      rect.setAttribute("role", "button");
      rect.setAttribute("tabindex", "0");
      rect.setAttribute("aria-label", name);
      rect.setAttribute("aria-pressed", String(name === picked));
    }
  }, [drawing, picked]);

  useLayoutEffect(() => {
    const start = inputAt.current;
    if (drawing === null || start === null) return;
    inputAt.current = null;
    const end = performance.now();
    const { core } = drawing;
    // The timeline keeps every measure until it is cleared, so each name
    // keeps only its last one; the observer of the check sees each as it comes.
    for (const [name, from, to] of [
      [steps.input, start, core.start],
      [steps.core, core.start, core.end],
      [steps.commit, core.end, end],
      [measure, start, end],
    ] as const) {
      performance.clearMeasures(name);
      performance.measure(name, { start: from, end: to });
    }
  }, [drawing]);

  // The read-back and the address wait for a pause in typing, so a key press
  // pays only for the drawing.
  useEffect(() => {
    if (drawing === null) return;
    const timer = setTimeout(() => {
      const { failure, pictures } = drawing;
      setReadBack(
        failure ??
          (pictures.length === 0
            ? "No picture. Fix the errors in the check panel."
            : pictures.map((p) => readBackOf(p.svg)).join("\n")),
      );
      if (edited.current) window.history.replaceState(null, "", encodeSource(source));
    }, 150);
    return () => clearTimeout(timer);
  }, [drawing, source]);

  const diagnostics = drawing?.diagnostics ?? none;
  const lines = useMemo(() => source.split("\n"), [source]);
  const marks = useMemo(
    () => (diagnostics.length === 0 ? null : markDiagnostics(source, diagnostics)),
    [source, diagnostics],
  );
  // A string, so that the gutter draws again only when a mark moves.
  const worst = useMemo(
    () => [...lineSeverities(diagnostics)].map(([line, severity]) => `${line}:${severity}`).join(),
    [diagnostics],
  );
  const first = drawing?.pictures[0];
  const shown = first ? lensOf(first.label) : null;

  // An edit replaces the source that a notice was about.
  const edit = (text: string) => {
    edited.current = true;
    setNotice(null);
    setSource(text);
  };

  // A change by a button, which Undo takes back.
  const apply = (text: string) => {
    setHistory((all) => [...all.slice(-49), source]);
    setPicked(null);
    edit(text);
  };

  const undo = () => {
    const last = history.at(-1);
    if (last === undefined) return;
    setHistory(history.slice(0, -1));
    setPicked(null);
    edit(last);
  };

  const choose = (index: number) => {
    const next = starts[index];
    if (!next) return;
    forget();
    setStart(index);
    apply(next.source);
  };

  const tap = (name: string) => {
    if (picked === null || picked === name) {
      setPicked(picked === null ? name : null);
      return;
    }
    const from = nameInSource(picked);
    const to = nameInSource(name);
    if (from === null || to === null) {
      setPicked(null);
      setNotice("A name with a quote in it cannot be linked here. Type the line in the editor.");
      return;
    }
    apply(addLine(source, `${from} -> ${to}`));
  };

  const boxName = (target: EventTarget) =>
    target instanceof Element ? target.getAttribute("data-name") : null;

  const onChange = (event: ChangeEvent<HTMLTextAreaElement>) => {
    inputAt.current = event.timeStamp;
    indents.current = true;
    setHistory([]);
    setPicked(null);
    edit(event.target.value);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Escape") {
      indents.current = false;
      return;
    }
    const plain = !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey;
    if (event.key !== "Tab" || !plain || !indents.current) return;
    event.preventDefault();
    // insertText keeps the undo history of the field. Where a browser lacks
    // it, the indent goes in by hand and the drawing follows.
    if (!document.execCommand("insertText", false, "  ")) {
      const field = event.currentTarget;
      field.setRangeText("  ", field.selectionStart, field.selectionEnd, "end");
      inputAt.current = event.timeStamp;
      edit(field.value);
    }
  };

  const onScroll = (event: UIEvent<HTMLTextAreaElement>) => {
    const { scrollLeft, scrollTop } = event.currentTarget;
    if (layers.current)
      layers.current.style.transform = `translate(${-scrollLeft}px, ${-scrollTop}px)`;
    if (gutter.current) gutter.current.style.transform = `translateY(${-scrollTop}px)`;
  };

  const pickLens = (lens: string) => {
    const { text, line } = withLens(source, lens);
    const refuse = `The lens tab cannot change the show line on line ${line} and keep what it says. Change the lens word on that line by hand.`;
    if (text === null || !ready) {
      if (text === null) setNotice(refuse);
      else apply(text);
      return;
    }
    try {
      const fix = lensFix(text, check(text), line);
      const next = fix ? applyEdits(text, fix.edits) : text;
      // The tab splits the line as the core does, and the core checks that
      // it did: a change that adds an error, other than the missing facts,
      // story, focus or owners of the line, changed what the line says, so
      // the source stays. The error of missing owners stays in the list,
      // because only the writer knows who owns what.
      const own = (d: Diagnostic) =>
        ["E0301", "E0303", "E0307", "E0309"].includes(d.code) && d.span.start.line === line;
      const errors = (t: string) =>
        check(t).filter((d) => d.severity === "error" && !own(d)).length;
      if (errors(next) > errors(source)) {
        setNotice(refuse);
        return;
      }
      apply(next);
      const focus = fix?.focus;
      if (focus) {
        // The writer chooses the centre, so the name is selected to type over.
        setNotice(
          `The lens tab put ${focus.name} at the centre, the thing with the most links. Type another name over it on line ${line} to choose the centre.`,
        );
        requestAnimationFrame(() => {
          const field = editor.current;
          if (!field) return;
          field.focus();
          field.setSelectionRange(focus.at, focus.at + focus.name.length);
        });
      }
    } catch (error) {
      setNotice(message(error));
    }
  };

  const select = (d: Diagnostic) => {
    const field = editor.current;
    if (!field) return;
    field.focus();
    field.setSelectionRange(offsetOf(source, d.span.start), offsetOf(source, d.span.end));
  };

  const tries = (starts[start]?.tries ?? []).filter((line) => !lines.includes(line));
  const flowShown = drawing?.pictures.some((p) => lensOf(p.label) === "flow") ?? false;

  return (
    <div className={styles.play} data-tool>
      <div className={styles.bar}>
        <fieldset className={styles.starts}>
          <legend className={styles.hidden}>Start from</legend>
          {starts.map(({ name }, index) => (
            <button
              key={name}
              type="button"
              className={styles.start}
              aria-pressed={index === start}
              onClick={() => choose(index)}
            >
              {name}
            </button>
          ))}
        </fieldset>
        <div className={styles.tools}>
          <Select
            label="Theme"
            value={theme}
            options={themes}
            onChange={(value) => setTheme(value as ThemeName)}
          />
          <Button
            onClick={() => {
              forget();
              setLayout((n) => n + 1);
            }}
          >
            Re-layout
          </Button>
        </div>
      </div>

      <div className={styles.split}>
        <div className={styles.left}>
          <div className={styles.editor}>
            <pre ref={gutter} className={styles.gutter} aria-hidden="true">
              <Gutter count={lines.length} worst={worst} />
            </pre>
            <div className={styles.stack}>
              <div ref={layers} className={styles.layers} aria-hidden="true">
                <pre className={styles.code}>
                  {lines.map((line, i) => (
                    // biome-ignore lint/suspicious/noArrayIndexKey: a line number is the identity of its row.
                    <Line key={i} text={line} />
                  ))}
                </pre>
                {marks !== null && (
                  // biome-ignore lint/security/noDangerouslySetInnerHtml: markDiagnostics escapes every character of the source.
                  <pre className={styles.marks} dangerouslySetInnerHTML={{ __html: marks }} />
                )}
              </div>
              <textarea
                ref={editor}
                className={styles.field}
                value={source}
                onChange={onChange}
                onKeyDown={onKeyDown}
                onFocus={() => {
                  indents.current = false;
                }}
                onScroll={onScroll}
                aria-label="horsegirl source"
                aria-describedby="playground-help"
                spellCheck={false}
                autoComplete="off"
                autoCapitalize="off"
                autoCorrect="off"
                wrap="off"
              />
            </div>
          </div>
          <p id="playground-help" className={styles.help}>
            Tab indents while you type. Press Escape, then Tab, to leave the editor. The address
            holds the source, so a link to this page opens what you wrote.
          </p>
          {notice && (
            <div className={styles.notice}>
              <Text size="sm" tone="danger">
                {notice}
              </Text>
            </div>
          )}
          <div className={styles.tries}>
            {tries.map((line) => (
              <button
                key={line}
                type="button"
                className={styles.try}
                onClick={() => apply(addLine(source, line))}
              >
                + {line}
              </button>
            ))}
            {history.length > 0 && (
              <Button size="sm" onClick={undo}>
                Undo
              </Button>
            )}
          </div>
          <div className={styles.panel}>
            <h2 className={styles.panelTitle}>$ horsegirl check</h2>
            {/* biome-ignore lint/a11y/noNoninteractiveTabindex: the list scrolls, and a scrolling region must take focus. */}
            <section className={styles.panelBody} tabIndex={0} aria-label="Diagnostics">
              <p className={styles.summary} aria-live="polite">
                {ready ? summary(diagnostics) : "Loading the core…"}
              </p>
              <ul className={styles.diagnostics}>
                {diagnostics.map((d, i) => (
                  <li
                    // biome-ignore lint/suspicious/noArrayIndexKey: two diagnostics can share a code and a span.
                    key={i}
                    className={styles[d.severity]}
                  >
                    <div className={styles.top}>
                      <span className={styles.diagCode}>
                        {d.severity}[{d.code}]
                      </span>
                      <Button size="sm" variant="ghost" onClick={() => select(d)}>
                        line {d.span.start.line}
                      </Button>
                      {d.fix && (
                        <Button
                          size="sm"
                          onClick={() => d.fix && apply(applyEdits(source, d.fix.edits))}
                        >
                          {d.fix.confidence === "safe" ? "Apply fix" : "Apply suggestion"}
                        </Button>
                      )}
                    </div>
                    <p>{d.message}</p>
                  </li>
                ))}
              </ul>
            </section>
          </div>
        </div>

        <div className={styles.right}>
          <div className={styles.lenses}>
            <SegmentedControl label="Lens" options={lenses} value={shown} onChange={pickLens} />
          </div>
          {flowShown && (
            <p className={styles.hint} aria-live="polite">
              {picked === null
                ? "Pick two boxes to link them."
                : `Now pick another box to link ${picked} to it.`}
            </p>
          )}
          <section
            ref={canvas}
            className={styles.canvas}
            // biome-ignore lint/a11y/noNoninteractiveTabindex: a picture wider than its box scrolls, and a scrolling region must take focus.
            tabIndex={0}
            aria-label="Picture"
            onClick={(event) => {
              const name = boxName(event.target);
              if (name !== null) tap(name);
            }}
            onKeyDown={(event) => {
              const name = boxName(event.target);
              if (name === null || (event.key !== "Enter" && event.key !== " ")) return;
              event.preventDefault();
              tap(name);
            }}
          >
            {loadError && <Text tone="danger">The core did not load: {loadError}</Text>}
            {!ready && !loadError && <Text tone="muted">Loading the core…</Text>}
            {drawing?.failure && <Text tone="danger">{drawing.failure}</Text>}
            {drawing && drawing.pictures.length === 0 && !drawing.failure && (
              <Text tone="muted">
                {source.trim() === ""
                  ? "Nothing to draw yet. Type a line such as you -> a horse."
                  : "No picture. The check panel names what to fix."}
              </Text>
            )}
            {drawing?.pictures.map((picture) => (
              <figure
                key={picture.label}
                className={theme === "plain" ? `${styles.picture} hg-brand` : styles.picture}
              >
                {drawing.pictures.length > 1 && <figcaption>{picture.label}</figcaption>}
                {/* biome-ignore lint/security/noDangerouslySetInnerHtml: the SVG is the output of the core of this commit. */}
                <div dangerouslySetInnerHTML={{ __html: picture.svg }} />
              </figure>
            ))}
          </section>
          <details className={styles.readPanel}>
            <summary>Read-back</summary>
            {/* biome-ignore lint/a11y/noNoninteractiveTabindex: the text scrolls, and a scrolling region must take focus. */}
            <section className={styles.panelBody} tabIndex={0} aria-label="Read-back">
              <pre className={styles.readBack}>{ready ? readBack : "Loading the core…"}</pre>
            </section>
          </details>
        </div>
      </div>
    </div>
  );
}
