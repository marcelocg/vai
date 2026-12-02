# 10. Mixed-crate layout and plain-Rust publishing

Status: accepted (2026-12-02). Decided in [Mixed-crate build integration](https://github.com/marcelocg/vai/issues/17).

## Context

ADR 0008 chose a stable source-to-source pipeline in which `vai-build` (build.rs) makes plain `cargo build` work. Cargo imposes three constraints:

- build scripts may write only to `OUT_DIR`, and `cargo publish` enforces this;
- target roots must be files in the package;
- `include!` can't carry inner attributes.

vai auto-discovers `.vai` file modules ([Paths, modules and visibility](https://github.com/marcelocg/vai/issues/9)). Lowering is per-file (ADR 0006), so a lowered file doesn't know about its sibling files.

## Decision

- **Development:** `vai-build` lowers each `.vai` file to exactly one `.rs` file under `OUT_DIR/vai/`, mirroring `src/`. It never writes to `src/`. Generated Rust is not committed. Rebuilds are triggered by `rerun-if-changed=src`, and only changed files are re-lowered.
- **Module glue is a build step, not Lowering:**
  - A vai parent gets `#[path = "<absolute>"] mod child;` for each child, whether `.vai` (in `OUT_DIR`) or `.rs` (in `src/`).
  - A `.rs` parent pulls in its vai children with one `include!(concat!(env!("OUT_DIR"), "/vai/<parent>/mods.rs"));` line.
  - `foo.vai` next to `foo.rs` is an error.
- **Root stubs:** every cargo target root stays a `.rs` file. For vai code, the root is a one-line `include!` stub, written by `cargo vai new` / `init`. Crate-level inner attributes live in the stub; in `lib.vai` / `main.vai` they are an error with a hint. There is no vai runtime crate; only `vai-build` is a build-dependency.
- **Publishing:** `cargo vai publish` stages a plain-Rust copy and publishes it:
  - Generated Rust in the normal layout, with relative `mod x;`;
  - no `build.rs` and no `vai-build`;
  - no `.vai` files.

  Consumers and docs.rs never build the vai compiler. Plain `cargo publish` still works but is discouraged.
- `vai lower` and the golden corpus show the staged, relative layout, never the absolute `OUT_DIR` glue.

## Considered options

- **Committing Generated Rust next to `.vai`:** rejected. It risks drift between source and output, and it needs a manual step before every `cargo build`.
- **`include!` for every module:** rejected. It breaks inner attributes and out-of-line `mod` resolution.
- **A `vai` macro crate for roots and modules:** rejected. It adds a dependency where one `include!` line does the job.

## Consequences

- Pure-vai crates carry one-line `.rs` stubs per target (`lib`, `main`, `tests/*`, `examples/*`, `benches/*`).
- The development and published layouts differ only in module glue. Lowering output is identical.
- A published vai crate is indistinguishable from a Rust crate, which is the strongest form of Crate interop.
