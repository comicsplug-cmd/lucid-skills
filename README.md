# Lucid Skills

Lucid Skills is a set of **substrate frameworks**. Each framework governs one
substrate or one aspect of one substrate — colour governs perceived light, graph
theory governs connection, harmonic theory governs sound and time — and installs
and runs on its own as a self-contained folder (`SKILL.md` + compiled binary pack
`framework.pb`).

**Fields** (`perception`, `time`, `space`, `quantity`, `symbol`, `life`, `value`,
`matter`) are build-time classifiers for browsing and coverage auditing. They are
never runtime dependencies and never nest frameworks. Frameworks are discovered
globally, then classified; fields are not containers.

All skill records use Protocol Buffers proto3 (`.textproto` for authoring,
deterministic binary wire format for runtime packs). JSON is banned for skill
data. All code is pure safe Rust with no `-sys` crates.

`V7.md` is the authoritative design. Read it before changing the model, layout,
schema, gates, binder, or CLI.

## The corpus

`Frameworks/` holds active frameworks. Each is gated L1–L4 before it may be
marked `active`.

| Framework | Substrate | Components | Guides |
|---|---|---|---|
| `color-theory` | perceived light | 2 | 3 |

Sources are verified verbatim with locators and retrieval dates. A guide with no
obligation, an obligation with no citation, or a guide with no falsifiable check
does not compile.

## Installing

`install.sh` (Linux/macOS) and `install.ps1` (Windows) build the `lucid` binary
and install only the small gateway router skill and single updater skill by
default. Frameworks are installed explicitly, never wholesale.

```sh
cargo build --release
./target/release/lucid install --frameworks color-theory \
  --source Frameworks --root /path/to/skills
```

Each installed folder contains only `SKILL.md` and `framework.pb`. Foreign skill
directories without a Lucid ownership marker are never overwritten or deleted.

## Commands

```sh
# build, from the .textproto tree
lucid gate [--tier L1|L2|L3|L4] [--frameworks DIR] [--include-draft]
lucid compile [--frameworks DIR] [--out DIR] [--commit SHA]
lucid index [--frameworks DIR] [--include-draft]

# bind and retrieve, from compiled packs only
lucid binds "<artifact text>" [--frameworks DIR | --pack FILE ...]
lucid retrieve <guide-id>[,...] --pack FILE
lucid list --pack FILE [--component ID]
lucid show <knowledge-id> --pack FILE
lucid check pack <file>

# delivery
lucid install (--frameworks a,b | --all | --router-only) --root DIR [--source DIR]
lucid installed --root DIR
```

`binds` scans the compiled substrate index before loading any guide body, so scan
cost stays flat with framework count. A framework engages on what an artifact
contains, not on how a task is described.

## Development checks (CI-equivalent)

```sh
cargo fmt --check
cargo run --release -p lucid-framework-codegen -- --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo build --release
./target/release/lucid gate --frameworks Frameworks
./target/release/lucid compile --frameworks Frameworks --out fw-out
./target/release/lucid compile --frameworks Frameworks --out fw-out2
diff -r fw-out fw-out2
```

## History

The craft-domain corpus (59 domains) is preserved at the `v6-final` git tag and
the `v6.0.0` Codeberg release.
