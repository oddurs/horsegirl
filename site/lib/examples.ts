// The files a reader can start the playground from, each with lines worth
// adding. tests/playground.test.ts checks every one with the core.

export type Example = { name: string; source: string; tries: readonly string[] };

const ridingSchool = `story lesson {
  rider -> app: ask for four
  app -> diary: hold a horse
  app -> payments: charge
  app -> texts: confirm
}

rider -x payments

rider { owner: Riders }
app, payments { owner: Office }
diary, texts { owner: Yard }

show flow
`;

const chores = `wake up -> feed: hay first
feed -> muck out
feed -> water
muck out -> turn out
water -> turn out
turn out -> breakfast

show flow
`;

export function examples(shop: string): readonly Example[] {
  return [
    {
      name: "Riding school",
      source: ridingSchool,
      tries: ["diary -> farrier: book shoes", "farrier { owner: Yard }"],
    },
    {
      name: "Online shop",
      source: shop,
      tries: ["Orders -> Warehouse: pack", "Warehouse -> Courier"],
    },
    {
      name: "Morning chores",
      source: chores,
      tries: ["breakfast -> ride", "wake up -x ride: not before breakfast"],
    },
    {
      name: "Blank page",
      source: "",
      tries: ["you -> a horse", "a horse -> a carrot: eats", "a carrot { owner: Kitchen }"],
    },
  ];
}
