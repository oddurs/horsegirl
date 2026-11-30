import type { Metadata } from "next";
import { PageHeader, Section } from "../../components/Shell";
import { drawGallery } from "../../lib/gallery.ts";
import { highlightHorsegirl } from "../../lib/highlight.ts";
import { CodeBlock, Figure } from "../../system";

export const metadata: Metadata = {
  title: "Gallery · horsegirl",
  description: "Pictures that the horsegirl program drew from the files beside them.",
};

export default function Gallery() {
  const pictures = drawGallery();
  return (
    <>
      <PageHeader
        title="Gallery"
        lede={
          <>
            The build of this site drew each picture with the horsegirl program of the same commit,
            from the file beside it. No picture is drawn by hand or kept as a file. All use the{" "}
            <code>flow</code> lens.
          </>
        }
      />
      {pictures.map((picture) => (
        <Section key={picture.name} id={picture.name.replace(/\.horse$/, "")} title={picture.name}>
          <Figure svg={picture.svg} />
          <CodeBlock label={picture.command} html={highlightHorsegirl(picture.source)} />
        </Section>
      ))}
    </>
  );
}
