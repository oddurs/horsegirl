import { Lenses } from "../components/Lenses";
import { Section } from "../components/Shell";
import { binaryPath } from "../lib/gallery.ts";
import { highlightHorsegirl } from "../lib/highlight.ts";
import { broken, checkBroken, drawLenses } from "../lib/lenses.ts";
import { readCommands, readSpec, readVersion } from "../lib/status.ts";
import { Button, CodeBlock, Frame, Grid, Heading, Inline, Stack, Table, Text } from "../system";

const install =
  "curl -fsSL https://raw.githubusercontent.com/oddurs/horsegirl/main/install.sh | sh";

const { facts, drawn } = drawLenses(binaryPath());
// The facts stand in two columns: the parts of the system, then the story.
const storyAt = facts.indexOf("story ");
const columns = [facts.slice(0, storyAt).trimEnd(), facts.slice(storyAt)];
const report = checkBroken(binaryPath());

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
      <Stack gap="7">
        <Grid columns="2" gap="6">
          <Heading level={1}>Write what is true. Choose how to look.</Heading>
          <Stack gap="4">
            <Text size="lg" tone="muted">
              horsegirl is a diagram language that an agent writes and a person reads. A file states
              the facts about a system once. A lens turns those facts into a picture.
            </Text>
            <Inline gap="3">
              <Button variant="primary" href="/play/">
                Open the playground
              </Button>
              <Button href="#install">Install</Button>
            </Inline>
          </Stack>
        </Grid>

        <Stack gap="3">
          <Frame bar={<span>examples/checkout.horse</span>}>
            <Lenses views={drawn} />
            <Grid columns="2" gap="0">
              {columns.map((column) => (
                <CodeBlock key={column} flush html={highlightHorsegirl(column)} />
              ))}
            </Grid>
          </Frame>
          <Text size="sm" tone="muted">
            Press a word after <code>show</code>. The facts stay the same. The build of this site
            drew each picture with <code>horsegirl draw</code>.
          </Text>
        </Stack>
      </Stack>

      <Section
        id="check"
        title="A mistake names its own fix."
        lede={
          <>
            <code>horsegirl check</code> says what is wrong, on which line, and what to do. A{" "}
            <code>-x</code> line is a rule, so a link that breaks it fails the build.
          </>
        }
      >
        <Grid columns="split" gap="4">
          <CodeBlock label="shop.horse" html={highlightHorsegirl(broken.trimEnd())} />
          <CodeBlock label="$ horsegirl check shop.horse" wrap>
            {report}
          </CodeBlock>
        </Grid>
      </Section>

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
        <Stack as="ol" gap="0" divided>
          {rules.map(({ rule, detail, code }) => (
            <li key={rule}>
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
        lede={`Version ${version}, for Linux and macOS on x86_64 and aarch64. The script checks the archive against the checksums of the release before it installs.`}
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
