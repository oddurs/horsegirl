import Image from "next/image";
import Link from "next/link";
import type { ReactNode } from "react";
import { basePath } from "../lib/base";
import { Container, Heading, Inline, NavLink, Stack, Text } from "../system";
import { Mark } from "./Mark";
import styles from "./Shell.module.css";

export type Place = { href: string; label: string };

function Links({ nav }: { nav: Place[] }) {
  return (
    <Inline gap="1">
      {nav.map(({ href, label }) => (
        <NavLink key={href} href={href}>
          {label}
        </NavLink>
      ))}
    </Inline>
  );
}

// The page shell: a skip link, the sticky header, one column of content and
// the footer.
export function Shell({ nav, children }: { nav: Place[]; children: ReactNode }) {
  return (
    <>
      <a className={styles.skip} href="#main">
        Skip to content
      </a>
      <header className={styles.header}>
        <Container>
          <Inline justify="between" gap="4">
            <Link className={styles.brand} href="/">
              <Image
                className={styles.brandIcon}
                src={`${basePath}/brand/cowgirl.webp`}
                alt=""
                width={48}
                height={44}
                unoptimized
                loading="eager"
              />
              <span className={styles.wordmark}>horsegirl</span>
            </Link>
            <nav aria-label="Site">
              <Links nav={nav} />
            </nav>
          </Inline>
        </Container>
      </header>
      <main id="main" className={styles.main}>
        <Container>
          <Stack gap="9">{children}</Stack>
        </Container>
      </main>
      <footer className={styles.footer}>
        <Container>
          <Inline justify="between" gap="4">
            <Inline gap="2">
              <Mark size={20} />
              <Text as="span" size="sm" tone="muted">
                horsegirl is free software under MIT or Apache-2.0.
              </Text>
            </Inline>
            <nav aria-label="Footer">
              <Links nav={nav} />
            </nav>
          </Inline>
        </Container>
      </footer>
    </>
  );
}

// The top of a page: its one h1, a lede, and anything that belongs beside them.
export function PageHeader({
  title,
  lede,
  children,
}: {
  title: string;
  lede?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <Stack gap="5">
      <Heading level={1}>{title}</Heading>
      {lede && (
        <Text size="lg" tone="muted">
          {lede}
        </Text>
      )}
      {children}
    </Stack>
  );
}

// A titled part of a page. The heading names the region for a screen reader.
export function Section({
  id,
  title,
  lede,
  children,
}: {
  id: string;
  title: string;
  lede?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <section id={id} className={styles.section} aria-labelledby={`${id}-title`}>
      <Stack gap="6">
        <Stack gap="3">
          <Heading level={2} id={`${id}-title`}>
            {title}
          </Heading>
          {lede && <Text tone="muted">{lede}</Text>}
        </Stack>
        {children}
      </Stack>
    </section>
  );
}
