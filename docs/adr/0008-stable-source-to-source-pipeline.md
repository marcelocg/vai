# 8. Stable source-to-source pipeline

Status: accepted (2026-12-01). Decided in [Compiler pipeline choice](https://github.com/marcelocg/vai/issues/14).

## Context

[Compiler pipeline options for vai → Rust](https://github.com/marcelocg/vai/issues/3) found three ways to hand vai to rustc:

- **(a)** A transpiler writing `.rs`, driven by `build.rs` or a cargo subcommand. Stable.
- **(b)** A `vai!` proc macro. Stable, but vai text must lex as Rust tokens.
- **(c)** A `rustc_driver` frontend. Nightly-pinned.

Rust has no `#line` directive, so only (b) and (c) give native diagnostics for free. ADR 0006 already made Lowering per-file and syntactic.

## Decision

- vai is a **source-to-source compiler on stable Rust**. Generated Rust is plain `.rs` text plus a span table for diagnostics.
- Generated Rust targets **edition 2024** with a **minimum supported Rust version of 1.97**. It never uses `#![feature]`.
- The compiler is written in Rust, structured as one core library with thin front ends:
  - `vai` core: parse → Lowering → print, plus the span table.
  - `vai-build`: build.rs integration. Plain `cargo build` works, with errors pointing at Generated Rust.
  - `cargo vai`: wraps cargo `build`/`check`/`test` with `--message-format=json` and rewrites diagnostics onto vai source.
  - `vai` CLI: `vai lower <file>` prints Generated Rust.
- Generated Rust items are ordinary crate items. Rust calls vai and vai calls Rust with no wrapper layer.

## Considered options

- **(b) proc macro / inline `vai! { }`:** rejected for v0. vai's `#` comments and its literal syntax don't survive Rust's lexer, and a second front end adds little.
- **(c) `rustc_driver`:** rejected. Every downstream crate would need the custom nightly driver, which breaks two-way Crate interop.
- **Hybrid (generator + macro, as cxx does):** rejected for v0 for the same reasons as (b).

## Consequences

- Diagnostic mapping is vai's own job: a span table plus JSON rewriting in `cargo vai` ([Diagnostic mapping strategy](https://github.com/marcelocg/vai/issues/15)).
- rust-analyzer and debuggers see Generated Rust.
- The golden corpus of `.vai` → Generated Rust pairs is the compiler's test suite.
- vai's syntax is free of Rust-token constraints.
