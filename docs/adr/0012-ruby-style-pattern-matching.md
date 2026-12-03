# 12. Ruby-style pattern matching

Status: accepted (2026-12-03). Decided in [Pattern matching syntax](https://github.com/marcelocg/vai/issues/19).

## Context

Rust has `match`, `if let`, `while let`, let-else, `matches!` and `name @ pat`. Earlier decisions constrain vai's spelling:

- `do` means closure ([Block and layout style](https://github.com/marcelocg/vai/issues/6));
- `@` means a self field or an attribute (ADR 0002, ADR 0005);
- `=` follows ADR 0001's declare / mutate / rebind rules.

Ruby 3 offers `case … in` and the boolean `expr in pattern`.

## Decision

- **Match** is `case x` with `in pat [if guard]` arms, each with a `then expr` one-liner or a block body. It is an expression and lowers to `match`.
- **Patterns** are Rust patterns with vai paths. The only change: `pat => name` replaces `name @ pat`.
- **Pattern test:** `expr in pat`.
  - In `if` / `elsif` / `while` it lowers to `if let` / `while let`, chaining with `&&` into let chains.
  - Elsewhere, without bindings, it lowers to `matches!`.
  - Elsewhere, with bindings, it is an error.
- **let-else** is `pat = expr else … end`.
- **Destructuring `=`** applies ADR 0001 to each name:
  - all names unbound → `let`;
  - all names `mut` bindings → destructuring assignment;
  - mixed → error.
- **Rejected for v0:** Ruby `case … when`, Elixir `case … do`, Rust `match … =>` arms, multi-clause functions and `with`.

## Consequences

- `=>` inside patterns means "bind as", and `in` means "matches".
- Let chains need edition 2024, which ADR 0008 already requires.
