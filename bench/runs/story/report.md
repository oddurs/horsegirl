# Benchmark report: story

100 tasks. 100 have a reply. A task with no reply scores as a failure.

| Score | Tasks |
| --- | ---: |
| Valid on the first try | 99 of 100 |
| Valid after one `fix` | 99 of 100 |
| Valid after one `fix`, with every expected fact | 96 of 100 |

## The diagnostics that replies hit most often

Counted on the first try. "Left" counts the replies that still have the code after one `fix`.

| Code | Replies | Times | Left | Meaning |
| --- | ---: | ---: | ---: | --- |
| `N0200` | 5 | 5 | 7 | A link or a rule ends in `?` in every statement, so it is a guess. |
| `W0107` | 2 | 4 | 2 | A thing has no link and no rule, so it stands alone in every picture. A link or a rule that names its group, at any depth, counts as its own. A link from a group to itself or to a part of it does not count, because `W0110` reports it and the picture leaves it out. A group needs no link of its own. |
| `W0111` | 2 | 2 | 0 | A bare name ends the line and ends in `?` with no space, as in `A -> Archive?`. Only a `?` on its own marks a guess, so the line states a firm link to a thing named `Archive?`. The safe fix adds the space and makes the link a guess. A name that must end in `?` is written in double quotes, as in `"Archive?"`. When the file writes the same name with its `?` where the `?` cannot be a guess, as in `Archive? -> Store` or `"Archive?"`, the name is a name and there is no warning. |
| `E0006` | 1 | 1 | 1 | A name or a value is missing. At the end of a line, the span is empty. |

## Each task

"Facts" counts the facts of the checker that the file states after one `fix`.

| Task | Title | First try | After `fix` | Facts | Diagnostics on the first try | First missing fact |
| --- | --- | --- | --- | ---: | --- | --- |
| 001 | A web shop's checkout | valid | valid | 8/8 |  |  |
| 002 | Signing in | valid | valid | 6/6 |  |  |
| 003 | A static blog | valid | valid | 9/9 |  |  |
| 004 | Two apps and one cache | valid | valid | 5/5 |  |  |
| 005 | Logs from three services | valid | valid | 9/9 |  |  |
| 006 | Sending an email | valid | valid | 6/7 |  | `Mail worker -> Mail queue: take` |
| 007 | A search box | valid | valid | 7/7 |  |  |
| 008 | Sensors on a farm | valid | valid | 9/9 |  |  |
| 009 | One service, three providers | valid | valid | 7/7 |  |  |
| 010 | A build pipeline | valid | valid | 11/11 |  |  |
| 011 | A chat app | valid | valid | 9/9 |  |  |
| 012 | A weather station | valid | valid | 11/11 |  |  |
| 013 | Resolving a name | valid | valid | 12/12 |  |  |
| 014 | Uploading a video | valid | valid | 10/10 |  |  |
| 015 | A library loan | valid | valid | 7/7 |  |  |
| 016 | A restaurant kitchen | valid | valid | 11/11 |  |  |
| 017 | Receiving a webhook | valid | valid | 7/7 |  |  |
| 018 | Offline sync | valid | valid | 9/9 |  |  |
| 019 | A multiplayer game | valid | valid | 7/7 |  |  |
| 020 | A nightly data load | valid | valid | 13/13 |  |  |
| 021 | Printing a document | valid | valid | 6/6 |  |  |
| 022 | Booking a ride | valid | valid | 9/9 |  |  |
| 023 | Feature flags | valid | valid | 11/11 |  |  |
| 024 | Recommendations | valid | valid | 10/10 |  |  |
| 025 | Backups | valid | valid | 7/7 |  |  |
| 026 | An online poll | valid | valid | 7/7 |  |  |
| 027 | A hospital admission | valid | valid | 8/8 |  |  |
| 028 | A web crawler | valid | valid | 10/10 |  |  |
| 029 | Monitoring | valid | valid | 13/13 |  |  |
| 030 | Services in a group | valid | valid | 8/8 |  |  |
| 031 | A private network | valid | valid | 8/8 |  |  |
| 032 | Two regions | valid | valid | 14/14 |  |  |
| 033 | Frontend and backend | valid | valid | 13/13 |  |  |
| 034 | A group inside a group | valid | valid | 11/11 |  |  |
| 035 | A cluster | valid | valid | 11/11 |  |  |
| 036 | A smart home | valid | valid | 12/12 |  |  |
| 037 | Four services | valid | valid | 14/14 |  |  |
| 038 | Office network | valid | valid | 13/13 |  |  |
| 039 | A compiler | valid | valid | 16/16 |  |  |
| 040 | Who owns what | valid | valid | 8/8 |  |  |
| 041 | Seams between teams | valid | valid | 9/9 |  |  |
| 042 | Service tiers | valid | valid | 7/7 |  |  |
| 043 | Languages of services | valid | valid | 7/7 |  |  |
| 044 | A group with an owner | valid | valid | 7/7 |  |  |
| 045 | Versions | valid | valid | 5/5 |  |  |
| 046 | Where things run | valid | valid | 8/8 |  |  |
| 047 | Five services and three teams | valid | valid | 14/14 |  |  |
| 048 | Parts with facts | valid | valid | 10/10 |  |  |
| 049 | What may fail | valid | valid | 7/7 |  |  |
| 050 | Who to call | valid | valid | 5/5 |  |  |
| 051 | No direct database access | valid | valid | 6/6 |  |  |
| 052 | A rule with a reason | valid | valid | 4/4 |  |  |
| 053 | Two apps, one rule | valid | valid | 9/9 |  |  |
| 054 | One link is a guess | valid | valid | 5/5 | W0111 |  |
| 055 | A guessed link with a label | valid | valid | 5/5 | N0200 |  |
| 056 | A guess and a rule | invalid | invalid | 6/7 | N0200 E0006 | `Accounts -x Frontend` |
| 057 | Legacy calls | valid | valid | 7/7 | W0111 |  |
| 058 | Layered architecture | valid | valid | 8/8 |  |  |
| 059 | Who reads the topic? | valid | valid | 7/9 |  | `Fraud -> Order topic: read ?` |
| 060 | Personal data rules | valid | valid | 7/7 |  |  |
| 061 | The checkout story | valid | valid | 8/8 |  |  |
| 062 | The login story | valid | valid | 7/7 |  |  |
| 063 | A refund in lanes | valid | valid | 9/9 | W0107 |  |
| 064 | A deploy | valid | valid | 10/10 |  |  |
| 065 | A story and a flow | valid | valid | 9/9 |  |  |
| 066 | Placing an order at a cafe | valid | valid | 6/6 |  |  |
| 067 | Two stories | valid | valid | 5/5 |  |  |
| 068 | OAuth | valid | valid | 9/9 |  |  |
| 069 | An incident | valid | valid | 9/9 | W0107 |  |
| 070 | A story with a guess | valid | valid | 7/7 | N0200 |  |
| 071 | A story across groups | valid | valid | 11/11 |  |  |
| 072 | A story and a rule | valid | valid | 6/6 |  |  |
| 073 | A name with a colon | valid | valid | 3/3 |  |  |
| 074 | A name with a comma | valid | valid | 3/3 |  |  |
| 075 | A port in a fact | valid | valid | 4/4 |  |  |
| 076 | A list in a fact | valid | valid | 4/4 |  |  |
| 077 | An arrow in a name | valid | valid | 3/3 |  |  |
| 078 | An at sign in a name | valid | valid | 3/3 |  |  |
| 079 | Braces in a name | valid | valid | 3/3 |  |  |
| 080 | Some names need quotes | valid | valid | 7/7 |  |  |
| 081 | A time in a fact | valid | valid | 4/4 |  |  |
| 082 | A group whose name has a colon | valid | valid | 6/6 |  |  |
| 083 | No quotes needed | valid | valid | 5/5 |  |  |
| 084 | A URL in a fact | valid | valid | 4/4 |  |  |
| 085 | An email in a fact | valid | valid | 4/4 |  |  |
| 086 | One link with evidence | valid | valid | 3/3 |  |  |
| 087 | Two links with evidence | valid | valid | 5/5 |  |  |
| 088 | Evidence and a guess | valid | valid | 5/5 | N0200 |  |
| 089 | A cited rule | valid | valid | 5/5 |  |  |
| 090 | A traced call path | valid | valid | 7/7 |  |  |
| 091 | A matrix | valid | valid | 7/7 |  |  |
| 092 | Rings around a thing | valid | valid | 10/10 |  |  |
| 093 | Two lenses | valid | valid | 7/7 |  |  |
| 094 | A whole shop | valid | valid | 23/23 |  |  |
| 095 | A data platform | valid | valid | 19/20 |  | `Spark -> Cache: write ?` |
| 096 | A bank transfer | valid | valid | 14/14 |  |  |
| 097 | Quotes and owners | valid | valid | 8/8 |  |  |
| 098 | A game backend | valid | valid | 12/12 |  |  |
| 099 | Hospital teams | valid | valid | 11/11 |  |  |
| 100 | A model in production | valid | valid | 13/13 | N0200 |  |
