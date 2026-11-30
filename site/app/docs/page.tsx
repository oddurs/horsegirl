import Link from "next/link";
import { PageHeader } from "../../components/Shell";
import { loadPages } from "../../lib/docs.ts";
import { Card, Grid, Text } from "../../system";

export default function DocsIndex() {
  return (
    <>
      <PageHeader
        title="Documentation"
        lede="The language, the lenses, the command line and the server. Each page describes what the program does today."
      />
      <Grid as="ul" min="md" gap="4">
        {loadPages().map((page) => (
          <Card as="li" key={page.slug}>
            <Link href={`/docs/${page.slug}/`}>
              <Text as="span" weight="medium">
                {page.title}
              </Text>
            </Link>
          </Card>
        ))}
      </Grid>
    </>
  );
}
