import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import { Playground } from "../../components/Playground";

export const metadata: Metadata = {
  title: "Playground · horsegirl",
  description:
    "Write horsegirl in the browser. The core runs as WebAssembly and draws on every key.",
};

// The build runs in site/, and the reference file lives at the repository root.
const shop = readFileSync(join(process.cwd(), "..", "examples", "checkout.horse"), "utf8");

// The playground of the home page at its own address, so old links still open.
export default function Play() {
  return (
    <>
      <h1 className="hidden-title">Playground</h1>
      <Playground shop={shop} />
    </>
  );
}
