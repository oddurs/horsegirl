// The horsegirl mark: a prize rosette whose centre is a small flow diagram,
// one thing linked to two. The header draws it from these shapes and
// app/icon.svg repeats them; tests/system.test.ts holds the two together.
export const mark = {
  viewBox: "0 0 32 40",
  tails: ["9,22 4.5,38 9.5,35 13.5,38.5 15.5,25", "23,22 27.5,38 22.5,35 18.5,38.5 16.5,25"],
  disc: { cx: 16, cy: 15, r: 13 },
  ring: { cx: 16, cy: 15, r: 10.25 },
  links: "M16 10V14M10.5 19V14H21.5V19",
  nodes: [
    { cx: 16, cy: 8.75, r: 2.25 },
    { cx: 10.5, cy: 19.5, r: 2.25 },
    { cx: 21.5, cy: 19.5, r: 2.25 },
  ],
} as const;
