import { readFileSync } from "node:fs";
import { join } from "node:path";
import { PageHeader, Section } from "../components/Shell";
import { binaryPath, draw, root } from "../lib/gallery.ts";
import { highlightHorsegirl } from "../lib/highlight.ts";
import { readCommands, readSpec, readVersion } from "../lib/status.ts";
import {
  Badge,
  Button,
  Card,
  CodeBlock,
  Figure,
  Frame,
  Grid,
  Heading,
  Inline,
  Stack,
  Table,
  Text,
} from "../system";
import styles from "./home.module.css";

const install =
  "curl -fsSL https://raw.githubusercontent.com/oddurs/horsegirl/main/install.sh | sh";

// The build runs in site/, and the reference file lives at the repository root.
const checkout = readFileSync(join(root, "examples", "checkout.horse"), "utf8");
const checkoutSvg = draw(binaryPath(), join(root, "examples", "checkout.horse")).svg;

const statements = [
  {
    who: "For the agent",
    what: "Five rules on one page. The check names the fix for each error, and describe reads each picture back as text.",
  },
  {
    who: "For the reader",
    what: "Pictures are plain by default and keep their shape when one line of the source changes.",
  },
  {
    who: "For the repository",
    what: "One file of facts draws many pictures, and the check fails the build when a fact breaks.",
  },
];

const rules = [
  {
    rule: "A name is a thing.",
    detail: "Names can have spaces. A thing exists when it is first mentioned.",
    code: "Web app",
  },
  {
    rule: "An arrow is a link.",
    detail:
      "Commas fan out. Words after the colon label the link. -x is a link that must not exist. A final ? marks a guess.",
    code: "Web app, Mobile app -> API gateway: HTTPS\nWeb app -x Postgres: never directly\nOrders -> Cache ?",
  },
  {
    rule: "Braces hold what is inside and what is known.",
    detail: "A bare name inside braces is a part. A key: value pair is a fact.",
    code: "Services { Orders, Payments, Notify }\nPayments { owner: Commerce }",
  },
  {
    rule: "A story is links in the order they happen.",
    detail:
      "Outside a story, order is free. Inside a story, the order you write is the order of events.",
    code: "story checkout {\n  Orders -> Payments: charge\n  Payments -> Notify: paid\n}",
  },
  {
    rule: "show picks a lens.",
    detail: "A lens says what position means. The same facts feed every lens.",
    code: "show flow\nshow sequence of checkout\nshow lanes of checkout",
  },
];

export default function Home() {
  const version = readVersion();
  return (
    <>
      <PageHeader
        title="Write what is true. Choose how to look."
        lede="horsegirl is a diagram language for the case where an agent writes the diagram and a person reads it. A file states the facts about a system once. A lens turns the same facts into a flow, a sequence or lanes."
      >
        <Badge tone="accent">Version {version} is released</Badge>
        <Inline gap="3">
          <Button variant="primary" href="/play/">
            Open the playground
          </Button>
          <Button href="/docs/">Read the docs</Button>
        </Inline>
      </PageHeader>

      <Stack gap="3">
        <Frame
          bar={
            <>
              <span>examples/checkout.horse</span>
              <span>show flow</span>
            </>
          }
        >
          <Figure bleed dots svg={checkoutSvg} />
          <div className={styles.source}>
            <CodeBlock flush html={highlightHorsegirl(checkout.trimEnd())} />
          </div>
        </Frame>
        <Text size="sm" tone="muted">
          The file is the reference file of the repository. The build of this site drew the picture
          with <code>horsegirl draw</code>, so the picture is what the program does today.
        </Text>
      </Stack>

      <Grid as="ul" columns="3" gap="4">
        {statements.map(({ who, what }) => (
          <Card as="li" key={who}>
            <Heading level={2} size="md">
              {who}
            </Heading>
            <Text size="sm" tone="muted">
              {what}
            </Text>
          </Card>
        ))}
      </Grid>

      <Section
        id="language"
        title="Five rules. That is all of it."
        lede={
          <>
            A person learns the language from this list. An agent learns it from the same rules,
            printed by <code>horsegirl spec</code>.
          </>
        }
      >
        <Stack as="ol" gap="0">
          {rules.map(({ rule, detail, code }) => (
            <li key={rule} className={styles.rule}>
              <Grid columns="split" gap="5">
                <Stack gap="1">
                  <Heading level={3}>{rule}</Heading>
                  <Text size="sm" tone="muted">
                    {detail}
                  </Text>
                </Stack>
                <CodeBlock html={highlightHorsegirl(code)} />
              </Grid>
            </li>
          ))}
        </Stack>
      </Section>

      <Section
        id="install"
        title="Install"
        lede="On Linux or macOS, on x86_64 or aarch64. The script checks the archive against the checksums of the release before it installs."
      >
        <CodeBlock label="Shell">{install}</CodeBlock>
        <Table caption="What the binary does">
          <thead>
            <tr>
              <th scope="col">Command</th>
              <th scope="col">What it does</th>
            </tr>
          </thead>
          <tbody>
            {readCommands().map(({ name, does }) => (
              <tr key={name}>
                <td>
                  <code>horsegirl {name}</code>
                </td>
                <td>{does}</td>
              </tr>
            ))}
          </tbody>
        </Table>
        <CodeBlock label="$ horsegirl spec">{readSpec().trimEnd()}</CodeBlock>
      </Section>
    </>
  );
}
