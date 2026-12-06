# Source registry

Where authority lives, per domain and area. A sweep consults this before searching.

Rules:

1. **One primary source per area.** More than one is a conflict waiting to happen.
2. **Prefer the specification or official docs** over tutorials, blog posts, and summaries.
3. **Record the URL, not a description.** "The Rust book" is not a URL.
4. **Note the retrieval pattern** — some sources have a changelog, some need a release-notes crawl.
5. **A missing entry is honest.** If no authority exists, say so and escalate rather than inventing
   one.

## Registry

| Domain | Area | Primary source | Pattern |
|---|---|---|---|
| `language-engineering` | `languages/rust/` | https://doc.rust-lang.org/stable/ | stable docs; crates via docs.rs with pinned version |
| `language-engineering` | `languages/rust/` (crates) | https://docs.rs/<crate>/<version>/ | pin the version from the project lockfile |
| `database-engineering` | `engines/postgres/` | https://www.postgresql.org/docs/current/ | current docs + release notes |
| `web-engineering` | — | https://developer.mozilla.org/en-US/docs/Web | MDN; platform features via caniuse |
| `android-engineering` | — | https://developer.android.com/ | platform docs + API diff reports |
| `devops-engineering` | — | upstream tool docs (docker, kubernetes, terraform) | per-tool changelogs |
| `cybersecurity-engineering` | — | https://nvd.nist.gov/ and vendor advisories | advisory feed, not scheduled |
| `ai-engineering` | — | provider docs (model APIs, SDKs) | per-provider changelog |
| `technical-research` | — | (method only) | see `standards/research.md` |

Unlisted domains have no registered authority yet. A sweep that reaches one of them must either
discover and propose a source, or escalate the gap — never verify against an unregistered secondary
source.

## Source quality ladder

1. Specification or standards document
2. Official reference documentation
3. Official changelog or release notes
4. Official tutorial or guide
5. Vendor blog announcing a change
6. Third-party article — **not acceptable as a sole source**

Anything at level 6 requires a second, independent source before a proposal may be written.
