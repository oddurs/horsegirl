import { join } from "node:path";
import type { Metadata } from "next";
import type { ReactNode } from "react";
import { Mark } from "../../components/Mark";
import { PageHeader, Section } from "../../components/Shell";
import { binaryPath, draw, root } from "../../lib/gallery.ts";
import { highlightHorsegirl } from "../../lib/highlight.ts";
import { primitives, ramps, reference, semantic } from "../../lib/tokens.ts";
import {
  Badge,
  Button,
  Callout,
  Card,
  CodeBlock,
  Figure,
  Frame,
  Grid,
  Heading,
  Inline,
  SegmentedControl,
  type Size,
  Stack,
  Table,
  Text,
} from "../../system";
import styles from "./design.module.css";
import { SelectDemo } from "./SelectDemo";

export const metadata: Metadata = {
  title: "Design · horsegirl",
  description:
    "The design system of the horsegirl website: brand, tokens, primitives and components.",
};

const drawn = draw(binaryPath(), join(root, "examples", "checkout.horse"));

const sizes: Size[] = ["xs", "sm", "md", "lg", "xl", "2xl", "3xl", "4xl"];
const spaces = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
const radii = ["sm", "md", "lg", "full"];
const shadows = ["sm", "md", "lg"];
const tones = ["neutral", "accent", "success", "warning", "danger"] as const;

const principles = [
  {
    title: "Plain first",
    text: "The diagram is the subject. The page around it is quiet: one family, a neutral ground, no ornament.",
  },
  {
    title: "Pink means horsegirl",
    text: "The accent marks the brand, the one action on a page and the focus ring. It is never decoration.",
  },
  {
    title: "Show real output",
    text: "Every picture on the site was drawn by the program when the site was built. Nothing is a mock-up.",
  },
];

// A colour chip. The swatch reads the token, so the page shows the value the
// site uses in the scheme the reader has.
function Chip({ token }: { token: string }) {
  return <span className={styles.chip} style={{ background: `var(--${token})` }} />;
}

function Swatch({ token, note }: { token: string; note?: string }) {
  return (
    <li className={styles.swatch}>
      <Chip token={token} />
      <Text as="span" size="xs" mono>
        {token}
      </Text>
      {note && (
        <Text as="span" size="xs" tone="muted" mono>
          {note}
        </Text>
      )}
    </li>
  );
}

function Sample({ label, children }: { label: string; children: ReactNode }) {
  return (
    <Stack gap="2">
      <Text as="span" size="xs" tone="muted" mono>
        {label}
      </Text>
      {children}
    </Stack>
  );
}

export default function Design() {
  const prim = primitives();
  const { light, dark } = semantic();
  const colours = [...light].filter(([name]) => name.startsWith("color-"));
  return (
    <>
      <PageHeader
        title="Design"
        lede="The design system of this site. Every page is built from these tokens, primitives and components, and from nothing else. The values below are read from the token files when the site is built."
      />

      <Section id="brand" title="Brand">
        <Grid columns="2" gap="5">
          <Card>
            <Inline gap="5" align="end">
              <Mark size={96} />
              <Mark size={48} />
              <Mark size={24} />
              <Mark size={16} />
            </Inline>
            <Text size="sm" tone="muted">
              The mark is a prize rosette with a small flow diagram at its centre: one thing linked
              to two. It is drawn in the accent, so it follows the reader's colour scheme.
            </Text>
          </Card>
          <Card>
            <Inline gap="2">
              <Mark size={40} />
              <Text as="span" size="3xl" weight="semibold">
                horsegirl
              </Text>
            </Inline>
            <Text size="sm" tone="muted">
              The name is always lower case, set in Inter Semibold with tight tracking. The mark
              sits to its left.
            </Text>
          </Card>
        </Grid>
        <Grid as="ul" columns="3" gap="4">
          {principles.map(({ title, text }) => (
            <Card as="li" key={title}>
              <Heading level={3}>{title}</Heading>
              <Text size="sm" tone="muted">
                {text}
              </Text>
            </Card>
          ))}
        </Grid>
      </Section>

      <Section
        id="palette"
        title="Palette"
        lede="The primitive colours. Nothing outside the token files uses them directly."
      >
        {[...ramps(prim)].map(([hue, steps]) => (
          <Stack key={hue} gap="2">
            <Heading level={3}>{hue}</Heading>
            <ul className={styles.ramp}>
              {steps.map(([name, value]) => (
                <Swatch key={name} token={name} note={value} />
              ))}
            </ul>
          </Stack>
        ))}
      </Section>

      <Section
        id="colour"
        title="Colour"
        lede="The semantic colours: what each one is for, and the primitive it takes in light and in dark."
      >
        <Table caption="Semantic colour tokens">
          <thead>
            <tr>
              <th scope="col">Token</th>
              <th scope="col">Light</th>
              <th scope="col">Dark</th>
            </tr>
          </thead>
          <tbody>
            {colours.map(([name, value]) => {
              const inLight = reference(value) ?? value;
              const inDark = reference(dark.get(name) ?? value) ?? inLight;
              return (
                <tr key={name}>
                  <td>
                    <code>--{name}</code>
                  </td>
                  <td>
                    <Inline gap="2">
                      <Chip token={inLight} />
                      <code>{inLight}</code>
                    </Inline>
                  </td>
                  <td>
                    <Inline gap="2">
                      <Chip token={inDark} />
                      <code>{inDark}</code>
                    </Inline>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </Table>
      </Section>

      <Section
        id="type"
        title="Type"
        lede="Inter for every word and JetBrains Mono for code. From md up each size is 1.2 times the one before."
      >
        <Stack as="ul" gap="0">
          {sizes.toReversed().map((size) => (
            <li key={size} className={styles.typeRow}>
              <Text as="span" size="xs" tone="muted" mono>
                size-{size} · {prim.get(`size-${size}`)}
              </Text>
              <Text
                as="span"
                size={size}
                weight={sizes.indexOf(size) >= 4 ? "semibold" : "regular"}
              >
                Write what is true.
              </Text>
            </li>
          ))}
        </Stack>
        <Grid columns="3" gap="4">
          <Sample label="weight-regular · 400">
            <Text size="lg">Choose how to look.</Text>
          </Sample>
          <Sample label="weight-medium · 500">
            <Text size="lg" weight="medium">
              Choose how to look.
            </Text>
          </Sample>
          <Sample label="weight-semibold · 600">
            <Text size="lg" weight="semibold">
              Choose how to look.
            </Text>
          </Sample>
        </Grid>
        <Sample label="font-mono">
          <CodeBlock html={highlightHorsegirl("Web app -> API gateway: HTTPS")} />
        </Sample>
      </Section>

      <Section
        id="space"
        title="Space"
        lede="One scale for padding, margin and gap, on a 4 px base."
      >
        <Stack as="ul" gap="2">
          {spaces.map((step) => (
            <li key={step} className={styles.spaceRow}>
              <Text as="span" size="xs" tone="muted" mono>
                space-{step} · {prim.get(`space-${step}`)}
              </Text>
              <span className={styles.spaceBar} style={{ width: `var(--space-${step})` }} />
            </li>
          ))}
        </Stack>
      </Section>

      <Section
        id="shape"
        title="Shape and elevation"
        lede="Four radii and three shadows. Only something that floats over the page casts a shadow."
      >
        <Grid min="sm" gap="4">
          {radii.map((r) => (
            <div key={r} className={styles.shape} style={{ borderRadius: `var(--radius-${r})` }}>
              <Text as="span" size="xs" mono>
                radius-{r}
              </Text>
            </div>
          ))}
          {shadows.map((s) => (
            <div key={s} className={styles.shape} style={{ boxShadow: `var(--shadow-${s})` }}>
              <Text as="span" size="xs" mono>
                shadow-{s}
              </Text>
            </div>
          ))}
        </Grid>
        <Table caption="Motion and layers">
          <thead>
            <tr>
              <th scope="col">Token</th>
              <th scope="col">Value</th>
            </tr>
          </thead>
          <tbody>
            {[...prim]
              .filter(([name]) => /^(duration|ease|layer|breakpoint|measure)-/.test(name))
              .map(([name, value]) => (
                <tr key={name}>
                  <td>
                    <code>--{name}</code>
                  </td>
                  <td>
                    <code>{value}</code>
                  </td>
                </tr>
              ))}
          </tbody>
        </Table>
      </Section>

      <Section
        id="primitives"
        title="Primitives"
        lede="Stack, Inline, Grid, Container, Text and Heading lay out every page. Their props take token steps and nothing else, and none of them accepts a class or a style."
      >
        <CodeBlock label="A card from primitives">
          {`<Stack gap="2">
  <Heading level={3}>For the agent</Heading>
  <Text size="sm" tone="muted">Five rules on one page.</Text>
</Stack>`}
        </CodeBlock>
      </Section>

      <Section
        id="components"
        title="Components"
        lede="Each interactive component has a hover, a pressed and a disabled state, and the one focus ring: press Tab to see it."
      >
        <Sample label="Button: primary, secondary, ghost; md and sm; disabled">
          <Inline gap="3">
            <Button variant="primary">Open the playground</Button>
            <Button>Read the docs</Button>
            <Button variant="ghost">Cancel</Button>
            <Button variant="primary" size="sm">
              Apply fix
            </Button>
            <Button size="sm">line 4</Button>
            <Button variant="primary" disabled>
              Disabled
            </Button>
            <Button disabled>Disabled</Button>
          </Inline>
        </Sample>
        <Sample label="SegmentedControl and Select">
          <Inline gap="4">
            <SegmentedControl
              label="Lens"
              defaultValue="flow"
              options={[
                { value: "flow", label: "Flow" },
                { value: "sequence", label: "Sequence" },
                { value: "lanes", label: "Lanes" },
              ]}
            />
            <SelectDemo />
          </Inline>
        </Sample>
        <Sample label="Badge">
          <Inline gap="2">
            {tones.map((tone) => (
              <Badge key={tone} tone={tone}>
                {tone}
              </Badge>
            ))}
          </Inline>
        </Sample>
        <Sample label="Callout">
          <Grid columns="2" gap="3">
            <Callout title="Note">A note adds what the text around it leaves out.</Callout>
            <Callout tone="accent" title="New in 0.2">
              Stories, the sequence and lanes lenses, and describe.
            </Callout>
            <Callout tone="success" title="Checked">
              The file has no errors.
            </Callout>
            <Callout tone="danger" title="Error">
              An error names its line, its cause and the fix.
            </Callout>
          </Grid>
        </Sample>
        <Sample label="Card">
          <Grid columns="3" gap="4">
            <Card>
              <Heading level={3}>For the agent</Heading>
              <Text size="sm" tone="muted">
                Five rules on one page.
              </Text>
            </Card>
          </Grid>
        </Sample>
        <Sample label="CodeBlock">
          <CodeBlock
            label="examples/shop.horse"
            html={highlightHorsegirl("Shop -> Payments: charge")}
          />
        </Sample>
        <Sample label="Frame and Figure">
          <Frame
            bar={
              <>
                <span>examples/checkout.horse</span>
                <span>show flow</span>
              </>
            }
          >
            <Figure bleed dots svg={drawn.svg} />
          </Frame>
        </Sample>
        <Figure
          svg={drawn.svg}
          caption={`Drawn by ${drawn.command} when this site was built, in the site's colours.`}
        />
      </Section>
    </>
  );
}
