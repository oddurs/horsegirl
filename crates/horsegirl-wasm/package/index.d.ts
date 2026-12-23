// The types of the npm package horsegirl. docs/diagnostics.md in the
// repository states the shape of a diagnostic.

/** A place in the source. Both numbers start at 1. A column counts Unicode scalar values. */
export interface Position {
  column: number;
  line: number;
}

/** A range of the source. `end` is exclusive. */
export interface Span {
  end: Position;
  start: Position;
}

export interface Edit {
  span: Span;
  text: string;
}

export interface Fix {
  confidence: "safe" | "suggested";
  description: string;
  edits: Edit[];
}

export interface Diagnostic {
  /** `E`, `W` or `N` and four digits. Stable across releases. */
  code: string;
  fix: Fix | null;
  /** Names the cause and says what to do next. */
  message: string;
  severity: "error" | "warning" | "note";
  span: Span;
}

export interface Fixed {
  /** The source with every safe fix applied. */
  text: string;
  /** How many fixes were applied. */
  applied: number;
  /** The diagnostics of `text`. */
  diagnostics: Diagnostic[];
}

export type ThemeName = "plain" | "rosette" | "blueprint" | "ink";

export interface DrawOptions {
  /** The title of each SVG document. The command line uses the file stem. Default: "diagram". */
  title?: string;
  /** A theme changes colours and the font, never a place. Default: "plain". */
  theme?: ThemeName;
}

export interface TextOptions {
  /** `text` draws the flow on character cells, as `horsegirl draw --to text` does. */
  format: "text";
  /** `ascii` or `boxes` for box-drawing glyphs. Default: "ascii". */
  chars?: "ascii" | "boxes";
  /** The most columns. A wider picture gives E0306 and no picture. Default: 100. */
  width?: number;
}

export interface TextPicture {
  /** The lens, as for `Picture`. */
  label: string;
  text: string;
}

export interface Picture {
  /** The lens, with `-2`, `-3` after it for a later `show` line of the same lens. */
  label: string;
  svg: string;
}

export interface Handoff {
  from: string;
  to: string;
  from_owner: string;
  to_owner: string;
  /** The number of the step that hands off. Absent for a flow. */
  step?: number;
}

/** The story that a sequence, lanes or storyline picture draws. */
export interface StoryRead {
  name: string;
  /** The steps that the picture draws, replies included. */
  steps: number;
  /** The steps that answer an open call. */
  replies: number;
  /** The names of the head boxes, from left to right. Empty for lanes and a storyline. */
  columns: string[];
  /** The owner of each lane, from top to bottom. Absent for a sequence and a storyline. */
  lanes?: string[];
  /** The names of the tracks of a storyline, from top to bottom at the left. */
  tracks?: string[];
}

/** The rings around the focus of a rings picture. */
export interface RingsRead {
  /** The thing at the centre. */
  focus: string;
  /** The names on each ring, from the centre out, each in sort order. */
  hops: string[][];
}

/** One box of a seams picture: an owner and the things it stands for. */
export interface SeamsOwner {
  /** The value of the key, or `no owner` for the things that state none. */
  name: string;
  things: number;
}

/** The links from the things of one owner to the things of another. */
export interface Seam {
  from: string;
  to: string;
  links: number;
}

/** The owners and the seams of a seams picture. */
export interface SeamsRead {
  /** The key of the fact that each box is a value of, such as `owner`. */
  by: string;
  /** Each box, in sort order of its value. */
  owners: SeamsOwner[];
  /** Each line from one box to another, the most links first. */
  seams: Seam[];
}

/** One box of a weight picture. */
export interface WeightBox {
  name: string;
  /** The number of the thing, or the sum of the parts of a group. */
  value: number;
  /** The group that holds the box, or null at the top level. */
  inside: string | null;
}

/** The boxes of a weight picture. */
export interface WeightRead {
  /** The key of the fact whose number sets each area. */
  by: string;
  /** The sum of the numbers of the boxes that no group holds. */
  total: number;
  /** Each box, the largest first. */
  boxes: WeightBox[];
}

/** One marked cell of a matrix picture: row (`from`) to column (`to`). */
export interface MatrixMark {
  from: string;
  to: string;
  /** The file states the link or the rule as a guess, with a final `?`. */
  guess: boolean;
}

/** The rows, columns and marks of a matrix picture. */
export interface MatrixRead {
  /** The names of the rows and columns, in the order of the grid. */
  order: string[];
  /** Each marked cell, in the order of the scene. */
  marks: MatrixMark[];
  /** Each cell that a `-x` rule keeps empty, in the same form. */
  rules: MatrixMark[];
}

/** What `horsegirl describe --json` prints for one picture, without its label. */
export interface Description {
  things: number;
  groups: number;
  links: number;
  deepest_path: string[];
  busiest: { name: string; links: number } | null;
  handoffs: Handoff[];
  width: number;
  height: number;
  /** A good picture has 0. */
  overlaps: number;
  crossings: number;
  /** Absent for a picture that draws no story. */
  story?: StoryRead;
  /** Absent for every lens but rings. */
  rings?: RingsRead;
  /** Absent for every lens but seams. */
  seams?: SeamsRead;
  /** Absent for every lens but weight. */
  weight?: WeightRead;
  /** Absent for every lens but matrix. */
  matrix?: MatrixRead;
}

export interface Described {
  label: string;
  description: Description;
  /** The text that `horsegirl describe` prints. */
  text: string;
}

/** A source with an error has no picture: `pictures` is empty and `diagnostics` says what to fix. */
export interface Drawn<P> {
  diagnostics: Diagnostic[];
  pictures: P[];
}

/**
 * Loads horsegirl.wasm. Call it once, and await it, before any other function.
 * By default it loads the file beside this module. Pass a URL, the bytes, a
 * Response or a compiled module to load it from elsewhere.
 */
export function init(
  wasm?: URL | string | BufferSource | Response | WebAssembly.Module,
): Promise<void>;

// Each function below throws an Error that starts with "horsegirl:" when the
// module traps, with the trap as its cause. The next call uses a new instance.

/** Every diagnostic of `source`, as `horsegirl check --json` gives them. */
export function check(source: string): Diagnostic[];

/** `source` with every safe fix applied, and the diagnostics that are left. */
export function fix(source: string): Fixed;

/** The pictures of `source`, one SVG for each `show` line, the same bytes as `horsegirl draw`. */
export function draw(source: string, options?: DrawOptions & { format?: "svg" }): Drawn<Picture>;

/** The text pictures of `source`, the same bytes as `horsegirl draw --to text`. */
export function draw(source: string, options: TextOptions): Drawn<TextPicture>;

/** What each picture of `source` shows, and its faults. */
export function describe(source: string, options?: DrawOptions): Drawn<Described>;

/**
 * The pictures of `draw`, each laid out from the places of the last picture of
 * `redraw` with its label, so a small edit moves few things. The module keeps
 * the places until `forget()` or a trap. A picture does not shrink when things
 * are deleted. One store serves the whole module, matched by label, so call
 * `forget()` when the source becomes another file.
 */
export function redraw(source: string, options?: DrawOptions): Drawn<Picture>;

/** Drops the places that `redraw` keeps, so that the next one starts anew. */
export function forget(): void;
