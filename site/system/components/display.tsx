import type { ReactNode } from "react";
import styles from "./display.module.css";

// The components that show something and take no input.

export type StatusTone = "neutral" | "accent" | "success" | "warning" | "danger";

// A short status, as a word or two beside a dot. The dot is decoration: the
// words carry the meaning.
export function Badge({ tone = "neutral", children }: { tone?: StatusTone; children: ReactNode }) {
  return (
    <span className={`${styles.badge} ${styles[tone]}`}>
      <span className={styles.dot} aria-hidden="true" />
      {children}
    </span>
  );
}

// A message that stands out from the text around it. The title says what kind
// it is in words, so colour is never the only sign of an error.
export function Callout({
  tone = "neutral",
  title,
  children,
  live,
}: {
  tone?: StatusTone;
  title?: string;
  children: ReactNode;
  live?: boolean;
}) {
  return (
    <div className={`${styles.callout} ${styles[tone]}`} role={live ? "status" : undefined}>
      {title && <strong className={styles.calloutTitle}>{title}</strong>}
      <div>{children}</div>
    </div>
  );
}

// A surface with an edge, for one item of a set.
export function Card({
  as: Tag = "div",
  children,
}: {
  as?: "div" | "li" | "article" | "section";
  children: ReactNode;
}) {
  return <Tag className={styles.card}>{children}</Tag>;
}

// A long line scrolls inside the block, so the block takes keyboard focus:
// without it a keyboard user cannot reach the end of the line.
export function CodeBlock({
  label,
  html,
  flush = false,
  wrap = false,
  children,
}: {
  label?: string;
  // Inside a Frame the block takes the frame's edge and has none of its own.
  flush?: boolean;
  // Lines of a program's messages break to fit. Source code does not.
  wrap?: boolean;
  // Highlighted source that the caller has escaped.
  html?: string;
  children?: ReactNode;
}) {
  return (
    <div className={styles.code}>
      {label && <span className={styles.codeLabel}>{label}</span>}
      <pre
        className={`${styles.pre} ${flush ? styles.flush : ""} ${wrap ? styles.wrap : ""}`}
        // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrolling region must take focus.
        tabIndex={0}
      >
        {html !== undefined ? (
          // biome-ignore lint/security/noDangerouslySetInnerHtml: the caller passes source that lib/highlight.ts escaped.
          <code dangerouslySetInnerHTML={{ __html: html }} />
        ) : (
          <code>{children}</code>
        )}
      </pre>
    </div>
  );
}

// A picture that horsegirl drew, on diagram paper. The picture takes the
// site's colours through .hg-brand. `dots` lays the paper's grid behind it.
export function Figure({
  svg,
  caption,
  dots = false,
  bleed = false,
}: {
  svg: string;
  caption?: ReactNode;
  dots?: boolean;
  // Inside a Frame the paper fills its pane and takes the frame's edge.
  bleed?: boolean;
}) {
  return (
    <figure className={`${styles.figure} ${bleed ? styles.bleed : ""}`}>
      <div
        className={`hg-brand ${styles.paper} ${dots ? styles.dots : ""}`}
        // biome-ignore lint/security/noDangerouslySetInnerHtml: the SVG is the output of our own program, drawn from a file of this repository.
        dangerouslySetInnerHTML={{ __html: svg }}
      />
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}

// A tool window: a bar of labels or controls over its content. A line parts
// each piece of the content from the next.
export function Frame({ bar, children }: { bar: ReactNode; children: ReactNode }) {
  return (
    <div className={styles.frame}>
      <div className={styles.frameBar}>{bar}</div>
      <div className={styles.frameBody}>{children}</div>
    </div>
  );
}

// A wide table scrolls sideways on a phone, so the wrapper is a named region
// that takes keyboard focus.
export function Table({ caption, children }: { caption: string; children: ReactNode }) {
  return (
    // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrolling region must take focus.
    <section className={styles.tableWrap} aria-label={caption} tabIndex={0}>
      <table className={styles.table}>
        <caption>{caption}</caption>
        {children}
      </table>
    </section>
  );
}
