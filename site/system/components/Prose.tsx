import styles from "./Prose.module.css";

// Long-form text from Markdown: the docs. Every element the renderer in
// lib/docs.ts writes gets its type and spacing here, from the tokens.
export function Prose({ html }: { html: string }) {
  return (
    <article
      className={styles.prose}
      // biome-ignore lint/security/noDangerouslySetInnerHtml: the HTML comes from the repository's own Markdown files, which are trusted input.
      dangerouslySetInnerHTML={{ __html: html }}
    />
  );
}
