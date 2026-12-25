"use client";

import { useState } from "react";
import styles from "./Lenses.module.css";

export type View = {
  show: string;
  question: string;
  released: boolean;
  svg: string;
};

// The last line of the file is the control: each word after `show` is a button,
// and the picture below follows. The facts do not change.
export function Lenses({ views }: { views: View[] }) {
  const [at, setAt] = useState(0);
  const view = views[at] as View;
  return (
    <>
      <fieldset className={styles.line} aria-label="Lens">
        <span className={styles.keyword} aria-hidden="true">
          show
        </span>
        {views.map(({ show }, index) => (
          <button
            key={show}
            type="button"
            className={styles.lens}
            aria-pressed={index === at}
            aria-label={`show ${show}`}
            onClick={() => setAt(index)}
          >
            {show.split(" ")[0]}
          </button>
        ))}
      </fieldset>
      {/* biome-ignore lint/a11y/noNoninteractiveTabindex: a scrolling region must take focus. */}
      <section className={styles.paper} aria-label={`Picture: show ${view.show}`} tabIndex={0}>
        <div
          className={`hg-brand ${styles.picture}`}
          // biome-ignore lint/security/noDangerouslySetInnerHtml: the SVG is the output of our own program, drawn from a file of this repository.
          dangerouslySetInnerHTML={{ __html: view.svg }}
        />
      </section>
      <p className={styles.question} role="status">
        <code>show {view.show}</code> {view.question}
        {!view.released && <span className={styles.next}> Comes with the next release.</span>}
      </p>
    </>
  );
}
