import Link from "next/link";
import { PageHeader } from "../../components/Shell";
import { groupPages, loadPages } from "../../lib/docs.ts";
import { Grid, Heading, Stack, Text } from "../../system";

export default function DocsIndex() {
  return (
    <Stack gap="7">
      <PageHeader title="Documentation" lede="Each page describes what the program does today." />
      {groupPages(loadPages()).map(({ title, pages }) => (
        <Stack key={title} gap="4">
          <Heading level={2} size="lg">
            {title}
          </Heading>
          <Stack as="ul" gap="0" divided>
            {pages.map((page) => (
              <li key={page.slug}>
                <Grid columns="split" gap="3">
                  <Link href={`/docs/${page.slug}/`}>
                    <Text as="span" weight="medium">
                      {page.title}
                    </Text>
                  </Link>
                  <Text size="sm" tone="muted">
                    {page.about}
                  </Text>
                </Grid>
              </li>
            ))}
          </Stack>
        </Stack>
      ))}
    </Stack>
  );
}
