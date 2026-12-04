# 13. Interpolation, heredocs and Ruby ranges

Status: accepted (2026-12-04). Decided in [Literals and strings](https://github.com/marcelocg/vai/issues/21).

## Context

Lowering is syntactic (ADR 0006), so a literal's Rust type must follow from its spelling. vai's taste reference is Ruby + Elixir, and its expected audience leans Ruby. Rust's format strings use `{}`, and Rust's ranges are the reverse of Ruby's: Rust `..` excludes the end, Ruby `..` includes it.

## Decision

- **Interpolation:** `"#{expr}"` lowers to `format!`. A bare identifier becomes an inline `{x}`; any other expression becomes a positional argument. Specs go after a colon (`#{x:.2}`).
  - Inside known formatting macros, the string merges straight into the macro's format string.
  - `{` and `}` in vai strings are always literal (escaped on lowering). `#{}` is the only placeholder, and `\#{` is a literal `#{`.
  - A plain literal is `&'static str`; an interpolated one is a `String`.
- **Heredocs:** `<<~TAG … TAG` with indentation stripped at compile time, and the raw form `<<~'TAG'`. Details follow Ruby ([Heredoc details](https://github.com/marcelocg/vai/issues/46), added 2026-12-04):
  - the final newline is kept;
  - code may follow `<<~TAG` on its line;
  - blank lines don't count towards the common indentation, and tabs advance to multiples of 8 columns;
  - the raw form turns off escapes as well as interpolation.

  Generated Rust has one string literal with `\n` escapes.
- **Other literals are Rust's:**
  - chars, byte, C and raw strings, escapes;
  - numbers with suffixes;
  - arrays, `[x; n]`, tuples, `vec(…)`, struct literals.

  There is no `&str`→`String` sugar, no `nil` and no hash literals. Writing `nil` as an expression or pattern is a vai error that points to `None` (added 2026-12-04).
- **Ranges use Ruby's meaning:**
  - `a..b` → `a..=b`;
  - `a...b` → `a..b`;
  - `a..` / `a...` → `a..`;
  - `..b` → `..=b`;
  - `...b` → `..b`.

  This applies in expressions, patterns and slices. Non-range `..` (rest patterns, struct update, `v[..]`) keeps Rust's meaning.

## Considered options

- **Rust range spelling:** rejected. It is a constant trap for the Ruby developers vai mostly targets.
- **Rust `{}` placeholders inside known formatting macros:** rejected. A string would mean different things depending on where it appears.

## Consequences

- Rust developers reading vai must learn that `..` includes the end. The spec carries a call-out.
- `0...n` is the recommended style for index loops. `0..n-1` can overflow for `n == 0` with unsigned types, and inclusive ranges are slightly slower in hot loops.
- Diagnostics show Rust's spelling (`..=`, `RangeInclusive`). Ranges are not rewritten in messages (ADR 0009).
