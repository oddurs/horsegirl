import Link from "next/link";
import type { ReactNode } from "react";
import styles from "./NavLink.module.css";

// A link in a list of places: the header, the footer and the docs. A site
// path goes through next/link so the base path is added. `block` fills the
// width of a column, as in a side list.
export function NavLink({
  href,
  block = false,
  children,
}: {
  href: string;
  block?: boolean;
  children: ReactNode;
}) {
  const className = `${styles.link} ${block ? styles.block : ""}`;
  return href.startsWith("/") ? (
    <Link className={className} href={href}>
      {children}
    </Link>
  ) : (
    <a className={className} href={href}>
      {children}
    </a>
  );
}
