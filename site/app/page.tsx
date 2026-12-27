import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Playground } from "../components/Playground";
import { Section } from "../components/Shell";
import { highlightHorsegirl } from "../lib/highlight.ts";
import { readCommands, readSpec, readVersion } from "../lib/status.ts";
import { CodeBlock, Grid, Heading, Stack, Table, Text } from "../system";

const install =
  "curl -fsSL https://raw.githubusercontent.com/oddurs/horsegirl/main/install.sh | sh";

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

// The build runs in site/, and the reference file lives at the repository root.
const shop = readFileSync(join(process.cwd(), "..", "examples", "checkout.horse"), "utf8");

export default function Home() {
  const version = readVersion();
  return (
    <>
      <h1 className="hidden-title">horsegirl: type a line, get a picture</h1>
      <Playground shop={shop} />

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
