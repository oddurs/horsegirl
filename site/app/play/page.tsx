import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import { Playground } from "../../components/Playground";
import { PageHeader } from "../../components/Shell";

export const metadata: Metadata = {
  title: "Playground · horsegirl",
  description:
    "Write horsegirl in the browser. The core runs as WebAssembly and draws on every key.",
};

// The build runs in site/, and the reference file lives at the repository root.
const checkout = readFileSync(join(process.cwd(), "..", "examples", "checkout.horse"), "utf8");

export default function Play() {
  return (
    <>
      <PageHeader
        title="Playground"
        lede="Write facts on the left. The core of horsegirl runs in this page as WebAssembly, the same code as the command line, and draws the picture on every key. Nothing goes to a server."
      />
      <Playground initial={checkout} />
    </>
  );
}
