import Link from "next/link";
import type { ButtonHTMLAttributes, ReactNode } from "react";
import styles from "./Button.module.css";

export type ButtonVariant = "primary" | "secondary" | "ghost";
export type ButtonSize = "sm" | "md";

type Common = { variant?: ButtonVariant; size?: ButtonSize; children: ReactNode };

type AsButton = Common &
  Omit<ButtonHTMLAttributes<HTMLButtonElement>, "className" | "style"> & { href?: undefined };
type AsLink = Common & { href: string; "aria-label"?: string };

// A button does something on this page. Given an href it is a link that looks
// like a button, for the one call to action a page has; a site path goes
// through next/link so the base path is added.
export function Button(props: AsButton | AsLink) {
  const { variant = "secondary", size = "md", children } = props;
  const className = `${styles.button} ${styles[variant]} ${styles[size]}`;
  if (props.href !== undefined) {
    const { href, "aria-label": label } = props;
    return href.startsWith("/") ? (
      <Link className={className} href={href} aria-label={label}>
        {children}
      </Link>
    ) : (
      <a className={className} href={href} aria-label={label}>
        {children}
      </a>
    );
  }
  const { variant: _v, size: _s, type = "button", ...rest } = props;
  return (
    <button className={className} type={type} {...rest}>
      {children}
    </button>
  );
}
