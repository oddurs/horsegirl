import type { Metadata } from "next";
import type { ReactNode } from "react";
import { Shell } from "../components/Shell";
import "../system/tokens/primitives.css";
import "../system/tokens/semantic.css";
import "../system/base.css";

export const metadata: Metadata = {
  title: "horsegirl",
  description: "An agent-first diagram language: state the facts once, choose a lens.",
};

const nav = [
  { href: "/play/", label: "Playground" },
  { href: "/docs/", label: "Docs" },
  { href: "/gallery/", label: "Gallery" },
  { href: "/design/", label: "Design" },
  { href: "https://github.com/oddurs/horsegirl", label: "GitHub" },
];

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <Shell nav={nav}>{children}</Shell>
      </body>
    </html>
  );
}
