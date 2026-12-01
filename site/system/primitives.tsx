import type { ElementType, HTMLAttributes, ReactNode } from "react";
import styles from "./primitives.module.css";

// The primitives take token steps and nothing else: no className and no style,
// so a page cannot step outside the scales. `as` picks the element, so the
// markup says what a thing is and the props say how it looks.

export type Space = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9";
export type Size = "xs" | "sm" | "md" | "lg" | "xl" | "2xl" | "3xl" | "4xl";
export type Weight = "regular" | "medium" | "semibold";
export type Tone = "default" | "muted" | "accent" | "danger" | "warning" | "success";
type Align = "start" | "center" | "end" | "baseline" | "stretch";
type Justify = "start" | "center" | "end" | "between";

type Base = Omit<HTMLAttributes<HTMLElement>, "className" | "style"> & {
  as?: ElementType;
  children?: ReactNode;
};

const cap = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);

function cx(...names: (string | false | undefined)[]): string {
  return names.filter(Boolean).join(" ");
}

// Safari drops the list role of a list with no markers, so a primitive that
// is a list says so.
function listRole(tag: ElementType): { role?: "list" } {
  return tag === "ul" || tag === "ol" ? { role: "list" } : {};
}

// `divided` rules a line above each item and gives it room on both sides.
export function Stack({
  as: Tag = "div",
  gap = "4",
  align,
  divided = false,
  ...rest
}: Base & { gap?: Space; align?: Align; divided?: boolean }) {
  return (
    <Tag
      className={cx(
        styles.stack,
        styles[`gap${gap}`],
        align && styles[`align${cap(align)}`],
        divided && styles.divided,
      )}
      {...listRole(Tag)}
      {...rest}
    />
  );
}

export function Inline({
  as: Tag = "div",
  gap = "3",
  align = "center",
  justify,
  wrap = true,
  ...rest
}: Base & { gap?: Space; align?: Align; justify?: Justify; wrap?: boolean }) {
  return (
    <Tag
      className={cx(
        styles.inline,
        styles[`gap${gap}`],
        styles[`align${cap(align)}`],
        justify && styles[`justify${cap(justify)}`],
        !wrap && styles.nowrap,
      )}
      {...listRole(Tag)}
      {...rest}
    />
  );
}

// Columns collapse to one below 40rem. `min` fills the row with as many
// columns as fit at that width.
export function Grid({
  as: Tag = "div",
  gap = "5",
  columns,
  min,
  ...rest
}: Base & { gap?: Space; columns?: "2" | "3" | "sidebar" | "split"; min?: "sm" | "md" }) {
  return (
    <Tag
      className={cx(
        styles.grid,
        styles[`gap${gap}`],
        columns && styles[`cols${cap(columns)}`],
        min && styles[`min${cap(min)}`],
      )}
      {...listRole(Tag)}
      {...rest}
    />
  );
}

export function Container({ as: Tag = "div", ...rest }: Base) {
  return <Tag className={styles.container} {...rest} />;
}

type TextProps = Base & {
  size?: Size;
  weight?: Weight;
  tone?: Tone;
  mono?: boolean;
  // A paragraph keeps to a readable measure unless it says otherwise.
  measure?: boolean;
};

function textClass({ size, weight, tone, mono, measure }: TextProps): string {
  return cx(
    styles.text,
    size && styles[`size${cap(size)}`],
    weight && styles[`weight${cap(weight)}`],
    tone && styles[`tone${cap(tone)}`],
    mono && styles.mono,
    measure && styles.prose,
  );
}

export function Text({
  as: Tag = "p",
  size,
  weight,
  tone,
  mono,
  measure = Tag === "p",
  ...rest
}: TextProps) {
  return <Tag className={textClass({ size, weight, tone, mono, measure })} {...rest} />;
}

const headingSize: Record<1 | 2 | 3 | 4, Size> = { 1: "4xl", 2: "2xl", 3: "lg", 4: "md" };

// The level is the outline of the page; the size is how loud it is. Most of
// the time the two agree, so size follows level unless it is given.
export function Heading({
  level,
  size,
  tone,
  ...rest
}: Omit<Base, "as"> & { level: 1 | 2 | 3 | 4; size?: Size; tone?: Tone }) {
  const Tag = `h${level}` as const;
  return (
    <Tag
      className={textClass({ size: size ?? headingSize[level], weight: "semibold", tone })}
      {...rest}
    />
  );
}
