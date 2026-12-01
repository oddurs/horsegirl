import type { ReactNode } from "react";
import styles from "./Specimen.module.css";

// The specimens of the /design page. Each shows one token by its name, so it
// sets that token inline: these are the only components that may read a
// primitive, because showing the primitives is their job.

export function Chip({ token }: { token: string }) {
  return <span className={styles.chip} style={{ background: `var(--${token})` }} />;
}

// A ramp of colour swatches, each with its name and value. Safari drops the
// list role of a list with no markers, so the list says so.
export function Ramp({ steps }: { steps: [string, string][] }) {
  return (
    // biome-ignore lint/a11y/noRedundantRoles: Safari drops the role of a list with list-style: none.
    <ul className={styles.ramp} role="list">
      {steps.map(([name, value]) => (
        <li key={name} className={styles.swatch}>
          <Chip token={name} />
          <span className={styles.label}>{name}</span>
          <span className={styles.note}>{value}</span>
        </li>
      ))}
    </ul>
  );
}

// One row of a scale: its label above or beside what it measures.
export function ScaleRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <li className={styles.row}>
      <span className={styles.note}>{label}</span>
      {children}
    </li>
  );
}

export function SpaceBar({ step }: { step: string }) {
  return <span className={styles.spaceBar} style={{ width: `var(--space-${step})` }} />;
}

export function Shape({
  radius,
  shadow,
  children,
}: {
  radius?: string;
  shadow?: string;
  children: ReactNode;
}) {
  return (
    <div
      className={styles.shape}
      style={{
        borderRadius: radius ? `var(--radius-${radius})` : undefined,
        boxShadow: shadow ? `var(--shadow-${shadow})` : undefined,
      }}
    >
      {children}
    </div>
  );
}
