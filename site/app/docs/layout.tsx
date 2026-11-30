import Link from "next/link";
import type { ReactNode } from "react";
import { loadPages } from "../../lib/docs.ts";
import { Grid, Stack, Text } from "../../system";
import styles from "./docs.module.css";

export default function DocsLayout({ children }: { children: ReactNode }) {
  const pages = loadPages();
  return (
    // "docs" names the region for scripts/check-a11y.mjs, which checks its prose.
    <div className="docs">
      <Grid columns="sidebar" gap="7">
        <nav aria-label="Documentation" className={styles.nav}>
          <Stack gap="2">
            <Text as="span" size="xs" weight="semibold" tone="muted">
              Documentation
            </Text>
            <Stack as="ul" gap="0">
              {pages.map((page) => (
                <li key={page.slug}>
                  <Link className={styles.link} href={`/docs/${page.slug}/`}>
                    {page.title}
                  </Link>
                </li>
              ))}
            </Stack>
          </Stack>
        </nav>
        {/* The root Shell already holds the one <main>, so the content is a plain div. */}
        <div>{children}</div>
      </Grid>
    </div>
  );
}
