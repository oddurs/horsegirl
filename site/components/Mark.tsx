import { mark } from "../lib/mark.ts";

// The mark in the page's colours: the accent for the rosette, the colour that
// reads on the accent for the diagram inside it. The text beside it names the
// site, so the picture is hidden from a screen reader.
export function Mark({ size = 28 }: { size?: number }) {
  return (
    <svg
      viewBox={mark.viewBox}
      width={(size * 32) / 40}
      height={size}
      aria-hidden="true"
      focusable="false"
    >
      {mark.tails.map((points) => (
        <polygon key={points} points={points} fill="var(--color-accent-hover)" />
      ))}
      <circle {...mark.disc} fill="var(--color-accent)" />
      <circle
        {...mark.ring}
        fill="none"
        stroke="var(--color-on-accent)"
        strokeOpacity="0.35"
        strokeWidth="0.9"
      />
      <path
        d={mark.links}
        fill="none"
        stroke="var(--color-on-accent)"
        strokeWidth="1.6"
        strokeLinejoin="round"
      />
      {mark.nodes.map((node) => (
        <circle key={`${node.cx},${node.cy}`} {...node} fill="var(--color-on-accent)" />
      ))}
    </svg>
  );
}
