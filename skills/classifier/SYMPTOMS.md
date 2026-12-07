# From what they said to what it is

A request from someone who does not build software describes a **result**. It
does not name a mechanism, and it will not contain the corpus's words — so
searching for its words returns nothing useful.

Three people, one problem:

| they said | what it is | corpus word |
|---|---|---|
| "it charged my customer twice" | the same request ran twice and was applied twice | idempotency |
| "the payment retried and duplicated" | same | idempotency |
| "POST /charges is not idempotent" | same | idempotency |

The first two are the common case. Both are reachable, but only after the
request is restated in the third register.

## The translation

Find the noun that names **the thing that went wrong**, then the corpus word for
it. The left column is how it arrives; the right column is what to search.

| what arrives | what to search |
|---|---|
| "charged twice", "billed two times", "double payment" | `idempotency` |
| "the site is down", "everything is offline", "500s everywhere" | `incident response` |
| "it works on my machine", "fine locally, broken deployed" | `config` |
| "the page takes forever", "crawls on a phone", "feels slow" | `performance` |
| "the list never finishes loading", "table of results hangs" | `pagination` |
| "it forgets where I was", "resets when I come back" | `lifecycle` |
| "the numbers don't match", "dashboard is wrong" | `data quality` |
| "nobody clicks", "impressions but no clicks" | `creative` |
| "spending and getting nothing", "stopped delivering" | `bidding`, `budget pacing` |
| "nobody signs up", "they visit and leave" | `landing page` |
| "nobody reads past the first line" | `hooks` |
| "it doesn't sound like us", "nobody remembers us" | `brand`, `voice` |
| "who is this even for" | `segmentation` |
| "people can't find it", "the menu is a monster" | `information architecture` |
| "people give up halfway", "they leave at payment" | `journeys` |
| "it looks cheap", "nothing lines up", "text is cramped" | `visual hierarchy`, `layout`, `typography` |
| "a user can see someone else's data" | `authorization` |
| "where do I put the password" | `secrets` |
| "someone can send us anything" | `input validation` |
| "npm says there's a vulnerability" | `dependency risk` |
| "how should I store this", "what columns does it need" | `schema design` |
| "this query takes ten seconds", "one endpoint is slow" | `query plans` |
| "the test goes red then green on its own" | `flaky` |
| "what should I even test" | `test strategy` |
| "the docs are wrong now", "nobody updates them" | `maintenance` |
| "is this still the current version", "is it supported" | `version check` |
| "two sources disagree" | `triangulation` |
| "the assistant makes things up", "invents facts" | `retrieval` |
| "different answer every time", "does what it wants" | `instruction english`, `ambiguity` |
| "we changed the prompt, did it help" | `evaluation` |
| "it forgets the earlier conversation" | `context budget` |
| "the bot did something I didn't ask for" | `agent safety` |
| "we keep re-arguing the same choice" | `adr` |
| "everything is tangled", "changing one breaks the other" | `boundaries`, `contracts` |
| "we can't rewrite it but must modernise" | `evolution` |
| "everything is urgent", "can't decide what's next" | `prioritisation` |
| "the user asked for a button" | `problem framing` |
| "did this feature do anything" | `outcomes` |
| "my PR keeps getting the same comments" | `author` |
| "this diff is too big" | `reading`, `size` |
| "Google shows nothing for my site" | `crawl index` |
| "what should I write about" | `keywords`, `intent` |
| "the layout jumps", "content flickers in" | `hydration` |
| "it loads one block at a time" | `state and data` |
| "my image is huge", "the deploy is slow" | `containers` |
| "the build fails randomly" | `pipelines` |
| "the release broke everything" | `rollout` |

A row that does not fit: name the mechanism in your own words and search that.
The table is the common cases, not the boundary of the corpus.

## Two searches, in this order

`lucid symptoms "<situation>"` matches **only** the trigger conditions — one
curated sentence per guide. It is precise and it is cheap. Try it first.

`lucid search "<mechanism>"` matches the guide bodies. It is broad, it is
noisier, and it is the fallback when the symptom is not in the table and the
trigger conditions do not carry the words.

Search the **mechanism**, not the complaint. `symptoms "it charged my customer
twice"` works because that phrasing is in the trigger. `symptoms "my customer
got billed two times"` may not — but `search "duplicate charge idempotency"`
will, because that is what the guide is about.

## Saying it back

Name the mechanism you inferred, in one line, before you start:

> I'm treating this as a duplicate-charge problem — the same request being
> applied twice. The fix is making the charge idempotent.

Two things happen. The person learns the word for their own problem, which is
the thing they came for and did not know to ask for. And if the guess is wrong
— the bank really did charge twice — one sentence corrects it, instead of a
whole answer being written about the wrong problem.

State the consequence in their terms, not the mechanism's: "so a retry cannot
take money twice", not "so the handler is idempotent". The second is what the
guide is about. The first is what they asked.
