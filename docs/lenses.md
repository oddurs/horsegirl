# Lenses

A `show` line picks a lens. A lens turns the facts of a file into a picture.
It binds a field of the facts to each channel of the picture, and those
bindings are its dials. The file states facts and never a position.

This page lists each lens that this version draws. A test makes the table from
`horsegirl_core::lens`, so the table and the program agree.

<!-- lenses: start -->
| Lens | Question | Dials | Needs | Solver |
| --- | --- | --- | --- | --- |
| `flow` | What depends on what. | `x: depth`, `inside: group`, `colour: owner` | links | layered |
| `sequence` | Who calls whom, in what order. | `x: thing`, `y: step` | story | sequence |
| `lanes` | Where the handoffs between owners are. | `x: step`, `y: owner` | story | layered |
| `matrix` | Every link, with no line to cross. | `x: to`, `y: from`, `mark: link` | links | grid |
| `rings` | How far a failure spreads from one thing. | `radius: hops from focus`, `colour: owner` | focus | radial |
| `seams` | Where owners depend on each other. | `thing: owner`, `size: things owned`, `thickness: crossing links` | owner | radial |
| `weight` | What is big. | `inside: group`, `area: size` | size | nested |
| `storyline` | Who works with whom, and when. | `x: step`, `y: closeness` | story | storyline |
<!-- lenses: end -->

## Which lens

Pick the lens by the question. Then check that the file holds the facts the
lens needs.

| If the question is | Use | The file must hold |
| --- | --- | --- |
| What depends on what? | `flow` | At least one link, as `A -> B`. |
| Who calls whom, in what order? | `sequence` | A `story` with steps, and `show sequence of <story>`. |
| Where are the handoffs between owners? | `lanes` | A `story` with steps, an `owner` fact on each thing, and `show lanes of <story>`. |
| Which thing links to which, with no line to cross? | `matrix` | At least one link, as `A -> B`. |
| How far does a failure spread from one thing? | `rings` | Links, and `show rings from <thing>`. |
| Where do owners depend on each other? | `seams` | Links, and an `owner` fact on at least two things. |
| What is big? | `weight` | A number on each thing, as `A { size: 10 }`. |
| Who works with whom, and when? | `storyline` | A `story` with steps, and `show storyline of <story>`. |

Each example below is drawn by the program when the site builds. A block that
does not draw fails `scripts/task build`.

## Channels and fields

A channel is a property of the picture. A field is what the facts say.

| Channel | What it sets |
| --- | --- |
| `x` | The position from left to right. |
| `inside` | The box that holds a thing. |
| `y` | The position from top to bottom. |
| `colour` | The palette slot of a thing. |
| `radius` | The distance of a thing from the centre of the picture. |
| `thing` | What one box of the picture stands for. |
| `size` | The size of a box. |
| `thickness` | The width of a line. |
| `mark` | What sits in a cell of a grid. |
| `area` | The area of a box. |

| Field | What it reads |
| --- | --- |
| `depth` | The longest path of links that leads to a thing. |
| `group` | The thing that holds a thing, as braces state it. |
| `owner` | The value of the `owner` fact. A part with no `owner` of its own takes the one of the nearest group around it that states one, in every lens. No other fact passes to a part. |
| `thing` | Each thing that a step of the story names, in the order of the file. |
| `step` | The place of a step in its story. |
| `hops from focus` | The fewest links between a thing and the thing after `from`, in either direction. |
| `things owned` | The things that state one value of the `owner` fact, or that a group with that value holds. |
| `crossing links` | The links from the things of one owner to the things of another. |
| `to` | The target of a link, along the columns of a grid. |
| `from` | The source of a link, down the rows of a grid. |
| `link` | A link between the thing of its row and the thing of its column. |
| `size` | The number of the `size` fact, or of the fact that `area` names. |

## flow

Dials: `x: depth`, `inside: group`, `colour: owner`. Needs: links.

The flow lens answers the question "what depends on what". A thing stands to
the right of each thing that links to it, so the picture reads from left to
right. A group is a box around the things it holds. Each thing takes the
palette slot of its `owner`: the first three owners take slots 1 to 3, and a
fourth owner takes slot 1 again.

```horsegirl draw
Web app, Mobile app -> API gateway
API gateway -> Orders
show flow
```

The flow lens orders things by their links. A file with `show flow` and no link
gives the error `E0301`, because there is nothing to order. A `-x` rule is not
a link.

`show flow { thickness: calls }` draws each link as wide as its number for the
field `calls`, in proportion to the largest, which is 6 px wide. The numbers
come from a table that `load` names. [Data](reference.md#data) states how a
row meets a link.

### Folded groups

A picture draws at most 60 boxes, the budget `lens::BUDGET`. A thing is
one box, and a group is one box around its parts. Over the budget, the lens
folds the group with the most things inside into one box, and folds again
until the picture fits. Only a group that holds no open group folds, so a
group folds after the groups inside it. A link to a thing inside a folded group ends at the
group box. Two links that then join the same two boxes are one link with the
labels of both, and a link inside the folded group is not drawn. The note
`N0300` names what was folded.

`show flow at depth 1` folds each top-level group on request. `at depth 2`
draws the top-level groups open and folds each group inside them.

### A link to a group

A link can start or end at a group:

```horsegirl draw
API gateway -> Services
Services -> Postgres
Services {
  Orders, Payments
}
show flow
```

The flow lens draws `API gateway -> Services` to the left border of the box of
`Services`, and `Services -> Postgres` from its right border. Such a link
enters no box inside the group. The lens ranks the group as one unit for the
link: each thing in `Services` stands to the right of `API gateway`, and to the
left of `Postgres`.

Other links can put things of a group on both sides of the other end of the
link. With `Orders -> Audit` and `Audit -> Payments`, `Orders` stands left of
`Audit` and `Payments` right of it. No rank of `Services` faces `Audit`, so
the lens puts `Audit` above or under the box of `Services`, and
`Audit -> Services` ends on the top or the bottom border of the box. The link
never enters the box (ADR-191).

A link between a group and a thing inside it, at any depth, or between a group
and itself, is not drawn. The file states that a box links to its own
contents, and the picture has no line for it. The check gives the warning
`W0110` for each such link, so the writer can link a thing outside the group
or two things inside it.

## sequence

Dials: `x: thing`, `y: step`. Needs: a story.

The sequence lens answers the question "who calls whom, in what order". It
draws one story. Each thing that a step names has a column: a box at the top
and a lifeline down from it. The columns stand in the order of the file, from
left to right. Each step is an arrow on its own row, so the picture reads from
top to bottom.

```horsegirl draw
Browser, Auth, Users db
story sign in {
  Browser -> Auth: POST /login
  Auth -> Users db: find user
  Users db -> Auth: user
  Auth -> Browser: 200
}
show sequence of sign in
```

A step `B -> A` that follows an open step `A -> B` is a reply. The lens draws
a reply as a dashed arrow, with the classes `link reply` in the SVG. The call
and its reply give an activation bar on the lifeline of `B`, from the row of
the call to the row of the reply. A bar inside another bar of the same thing
stands half a bar to the right. A step from a thing to itself is a loop to
the right of its lifeline.

A label never lies across a lifeline or a bar. It takes the free gap nearest
the middle of its arrow, and a column moves right until a gap holds the label.

The sequence lens draws no group and no colour. A group that a step names is
a column like any other thing. A thing that no step names is not drawn. A
step between a group and a thing inside it is drawn, so `check` gives no
`W0110` for a step of the story that a `show sequence of` line names. A link
that is no step of that story gets `W0110`.

`show sequence` with no story in the file gives `E0301`, and so does
`show sequence of S` when the story `S` has no step. A `where` clause that
keeps no step gives `E0304`: a step is drawn only when the clause keeps both
of its things. A `show sequence`
line must name its story with `of`: with no `of`, `check` gives `E0303` and a
fix that adds the first story. The keywords `from` and `by` take a name as
`of` does, so `show sequence from S` and `show sequence by S` draw the story
`S` too, with no warning. Write `of`, as the card does. `at depth` has no
effect on a sequence: the lens draws no group, so every depth gives the same
picture, with no warning. `draw --to mermaid` writes the participants of a
sequence in the order of its columns. The lens draws in pixels only, so
`draw --to text` gives `E0302` for it.

## lanes

Dials: `x: step`, `y: owner`. Needs: a story, and an `owner` fact on each
thing.

The lanes lens answers the question "where are the handoffs between owners".
It draws one story. Each `owner` has a lane: a band across the picture. The
lanes stand from top to bottom in the order that the story first meets each
owner. Each step runs from left to right, so the picture reads along x in
the order of the steps.

```horsegirl draw
Web app { owner: Apps }
API gateway { owner: Platform }
Orders { owner: Commerce }
story checkout {
  Web app -> API gateway: POST /checkout
  API gateway -> Orders: create
}
show lanes of checkout
```

The lens draws a box for each step, not a box for each thing. The first box
is the thing that the first step starts at. Step `k` runs from the latest box
of its thing to a new box of the thing that it reaches, in column `k`. So a
thing that the story reaches three times has three boxes, and no step runs
back to the left. Each label starts with the number of its step, as in
`1. POST /checkout`, so a reader can follow the steps from lane to lane.
The number counts every step of the story: when a `where` clause drops a
step, the steps after it keep their numbers, so step 2 reads `2.` even if
step 1 is not drawn. When several steps leave one box, each leaves at a
height of its own, so no two steps share a line. The box grows when its
steps need more room than its height, so no label lies on the line of
another step.

A handoff between two lanes that are not neighbours crosses the lanes
between them. That is no overlap. A thing with no `owner` goes in the lane
`no owner`, and `check` gives `W0221`, which names each such thing. The lens
draws no group. A step between a group and a thing inside it is drawn, so
`check` gives no `W0110` for a step of the story that a `show lanes of` line
names. A link that is no step of that story gets `W0110`.

`show lanes` with no story in the file gives `E0301`. A `show lanes` line
must name its story with `of`, as a `show sequence` line must. The lens
draws in pixels only, so `draw --to text` gives `E0302` for it.

The width of a lanes picture grows with the steps of its story. A lanes
picture stays within 2400 px, the budget `lens::LANES_WIDTH`, measured
without the margin. A screen 1920 px wide shows a picture of that width with
its 14 px labels at 11 px, the smallest text that stays easy to read. The
sign-in story of 11 steps draws 1857 px wide, so a story of about 14 such
steps fits. A wider picture is still drawn, and `check` gives the note
`N0301`. The note names the story, says to split it, and names the last step
of the longest start of the story that fits.

## matrix

Dials: `x: to`, `y: from`, `mark: link`. Needs: at least one link.

The matrix lens answers the question "every link, with no line to cross".
Each thing of the file gets one row and one column, in the order of first
mention. A link `A -> B` puts a mark in the row of `A` and the column of `B`.
No line joins two things, so no two links can cross. A faint guide runs
between each two rows and each two columns, and at the edges of the grid, so
the eye can follow a mark back to its names.

```horsegirl draw
Web app, Mobile app -> API gateway
API gateway -> Payments, Orders
Orders -> Payments: charge
Orders -> Postgres: save
Payments -> Notify: paid ?
Web app, Mobile app -x Postgres: never directly
show matrix
```

A group is a row and a column like any other thing: the matrix draws no group
box, so it marks a link between a group and a thing inside it. `check` gives
no `W0110` for such a link when every `show` line of the file picks a lens
that draws it. `at depth` has no effect. A `where` clause selects the things
first and draws a row and a column for each selected thing, with a mark for
each link between them.

A rule `A -x B` puts a cross in the cell that a link `A -> B` would mark, so a
reader sees which empty cells must stay empty. A link that breaks the rule is
the error `E0500`, so no cell holds both. The mark of a guess is an open
square, and the cross of a guessed rule has an open centre. The matrix shows no label
of a link.

`describe` reads a matrix picture back as its order of rows and columns, each
marked cell and each cell with a rule. A guess ends in `?`:

```text
Matrix: 7 things, 7 marks and 2 rules.
Order: Web app, Mobile app, API gateway, Payments, Orders, Postgres, Notify.
Marks: Web app -> API gateway, Mobile app -> API gateway, API gateway -> Payments, API gateway -> Orders, Orders -> Payments, Orders -> Postgres, Payments -> Notify ?.
Rules: Web app -x Postgres, Mobile app -x Postgres.
```

A file with no link gives `E0301`. The lens draws in pixels only, so
`draw --to text` gives `E0302` for it, and `draw --to mermaid` gives `E0601`.

## rings

Dials: `radius: hops from focus`, `colour: owner`. Needs: a focus, the thing
after `from`.

The rings lens answers the question "how far does a failure spread from one
thing". The thing after `from` is the focus, at the centre. Each other thing
stands on a ring around it: ring 1 holds the things one link from the focus,
ring 2 the things two links away, and so on. A link counts in either
direction, because a failure reaches a caller and a callee. Each thing takes
the palette slot of its `owner`, as in a flow (ADR-271).

```horsegirl draw
Web app, Mobile app -> API gateway
API gateway -> Payments, Orders
Orders -> Payments: charge
Orders -> Postgres: save
Payments -> Notify: paid
Notify -> Events: publish
Events -> Email provider: send
Web app, Mobile app { owner: Apps }
API gateway, Postgres, Events { owner: Platform }
Orders, Payments { owner: Commerce }
Notify { owner: Growth }
show rings from Payments
```

A thing that no path of links reaches from the focus is not drawn. A `-x`
rule is no link. The lens draws no group: a group is a box like any other
thing, and braces are no link, so a group with no link of its own is not
drawn. A link between a group and a thing inside it is drawn, so `check`
gives no `W0110` for it. `at depth` has no effect. A `where` clause selects
the things first, and the rings count the links among them.

Each link is a straight line between the borders of its two boxes, with its
label on the line. No two boxes overlap. A label that finds no clean place on
its line is drawn at the place that covers the least, and `describe` counts
what it covers as an overlap. A link from a thing to itself is not drawn,
and `describe` does not count it, until item 0257 draws loops. Two links
between the same two things and a line that passes a box are not yet drawn
well either (item 0257).

`describe` reads a rings picture back as the focus, the things of each ring
in sort order, and the handoffs between owners:

```text
Rings from Payments: 9 things within 3 hops, 9 links.
1 hop: API gateway, Notify, Orders.
2 hops: Events, Mobile app, Postgres, Web app.
3 hops: Email provider.
```

`show rings` with no `from`, a name after `from` that is no thing, and a
focus that the `where` clause leaves out each give `E0307`. The message
names the closest thing within two edits, and the suggested fix writes it.
A name further from every thing gets the list of things and no fix. `of` and `by` read
as `from` does. The lens draws in pixels only, so `draw --to text` gives
`E0302` for it, and `draw --to mermaid` gives `E0601`.

## seams

Dials: `thing: owner`, `size: things owned`, `thickness: crossing links`.
Needs: two values of `owner` among the things that the picture draws.

The seams lens answers the question "where do owners depend on each other".
A box stands for one owner and holds no box: it stands for each thing of that
owner. A box of more things is larger. A line runs from one owner to another
for the links from the things of the first to the things of the second. Its
label is the number of links, and it is as wide as that number, as
`thickness` draws it: the line of the most links is 6 px wide, and each other
line is wide in proportion (ADR-279).

```horsegirl draw
Web app, Mobile app -> API gateway
API gateway -> Payments, Orders
Orders -> Payments: charge
Orders -> Postgres: save
Payments -> Notify: paid
Notify -> Events: publish
Events -> Email provider: send
Web app, Mobile app { owner: Apps }
API gateway, Postgres, Events { owner: Platform }
Orders, Payments { owner: Commerce }
Notify { owner: Growth }
Email provider { owner: External }
show seams by owner
```

A thing goes in the box of its `owner`. A part that states no `owner` takes
the `owner` of the nearest group around it that states one. A thing with no
`owner` goes in the box `no owner`, which comes last. A group is drawn only
when it has a link of its own: a group with no link stands for nothing that the
picture shows, and its own `owner` does not count. A link between two things of one owner is no
seam, and the picture does not draw it. Links in both directions between two
owners are two lines that bend apart. A line is dashed when each of its links
is a guess.

`by` names the key of the fact: `show seams by team` draws a box for each
`team`, and `show seams` alone draws a box for each `owner`. `of` and `from`
read as `by` does. Every box stands on one ring, and the boxes with the most
lines between them stand next to each other. One ring holds about 12 owners
well; with more, the boxes and their labels crowd. The lens draws no group,
so `check` gives no `W0110` for a link between a group and its part when the
two have different owners. `at depth` has no effect. A `where`
clause selects the things first, and the boxes count the selected things. It
changes no owner.

`describe` reads a seams picture back as each owner with its things, in sort
order, and each seam with its links, the most first:

```text
Seams by owner: 5 boxes, 6 seams, 8 crossing links.
Boxes: Apps (2 things), Commerce (2 things), External (1 thing), Growth (1 thing), Platform (3 things).
Seams: Apps -> Platform (2 links), Platform -> Commerce (2 links), Commerce -> Growth (1 link), Commerce -> Platform (1 link), Growth -> Platform (1 link), Platform -> External (1 link).
```

A picture whose drawn things state fewer than two values of the key gives
`E0309`; the box `no owner` does not count. The message names the drawn
things that state none and shows a fact to add. Some cases get a suggested
fix:

- A key within two edits of a key of the file: the fix writes that key.
- A value of a key after `of`, `from` or `by`, as in `show seams of
  Commerce`: the fix writes `by owner`.
- A thing after `of`, `from` or `by`: the fix writes `show rings from` the
  thing.
- No `by`, in a file with one key and no `owner`: the fix adds `by` and that
  key.

A `where` clause that leaves fewer than two values, where the file has two,
gets the error on the clause. The lens draws in pixels only, so
`draw --to text` gives `E0302` for it, and `draw --to mermaid` gives `E0601`.

## weight

Dials: `inside: group`, `area: size`. Needs: a number on a thing.

The weight lens answers the question "what is big". Each thing that holds
nothing is a box, and its area is in proportion to its number. A group is a box
around the things that it holds, and its number is their sum. A number that a
group states itself is not read. The picture draws no link.

The number is the fact `size`. `show weight { area: K }` reads the fact `K`
instead. A table that `load` names can give it: [Data](reference.md#data)
states how. A number is digits with at most one point, such as `4100` or `2.5`,
and 1000000000000000 at the most.

```horsegirl draw
Web app { lines: 5200 }
Services {
  Orders { lines: 4100 }
  Payments { lines: 2600 }
  Notify { lines: 900 }
}
Platform {
  Postgres { lines: 1500 }
  Events { lines: 700 }
}
show weight { area: lines }
```

Each box keeps its exact area, however thin. A name that does not fit its box
is left out of the picture, and `check` gives the note `N0302` with the name.
The number stands under the name where both fit. `describe` lists every box.

A thing with no number, with a text, with 0 or with a larger number is not drawn, and `check` gives
the warning `W0310` with its name. When no thing has a number above 0, `check`
gives the error `E0301`. When the numbers lie so far apart that an area is
wrong by more than 2 percent, `check` gives the warning `W0311`.

`at depth N` draws a group at level `N` as one box with its sum. A `where`
clause selects the things first. A group that keeps none of its parts is not
drawn.

`describe` reads a weight picture back as the boxes that no group holds, then
the parts of each group, the largest first, each with its part of the total:

```text
Weight by lines: 6 things in 2 groups, total 15000.
Largest first: Services 7600 (51%), Web app 5200 (35%), Platform 2200 (15%).
In Services: Orders 4100 (27%), Payments 2600 (17%), Notify 900 (6%).
In Platform: Postgres 1500 (10%), Events 700 (5%).
```

The read-back ends with the drawn size and the count of overlaps. The lens
draws in pixels only, so `draw --to text` gives `E0302` for it.

## storyline

Dials: `x: step`, `y: closeness`. Needs: a story.

The storyline lens answers the question "who works with whom, and when". It
draws one story. Each thing that a step names has a track: a line from left to
right, with the name of the thing at its left end. Each step is an arrow from
the track of its source to the track of its target, and the two tracks are
neighbours at that step. The label starts with the number of the step. A step
from a thing to itself draws its label over the track and no arrow. A guess
draws dashed. A guessed step from a thing to itself draws a small dashed loop
under its track. A reply draws as any other step, as in `lanes`.

```horsegirl draw
Browser, Auth, Users db
story sign in {
  Browser -> Auth: POST /login
  Auth -> Users db: find user
  Users db -> Auth: user
  Auth -> Auth: check password
  Auth -> Browser: 200
}
show storyline of sign in
```

The storyline lens draws no group and no colour. A group that a step names has
a track like any other thing. A thing that no step names is not drawn. A step
between a group and a thing inside it is drawn, so `check` gives no `W0110`
for a step of the story that a `show storyline of` line names.

`show storyline` with no story in the file gives `E0301`. A `show storyline`
line must name its story with `of`, as a `show sequence` line must. A `where`
clause that keeps no step gives `E0304`. The lens draws in pixels only, so
`draw --to text` gives `E0302` for it, and `draw --to mermaid` gives `E0601`.

`describe` reads a storyline back as its steps, the tracks from top to bottom
at the left, and the crossings of two tracks:

```text
Storyline of checkout: 7 steps between 8 things.
Tracks: Web app, API gateway, Orders, Payments, Postgres, Notify, Events, Email provider.
Drawn size: 834.59 by 236.46 pixels.
0 overlaps and 1 crossing.
```

The order of the tracks is chosen by a search, so it is not always the order
with the fewest crossings. Each line stays within 30 px of its packed height,
so a picture is at most 60 px higher than the packed one.
