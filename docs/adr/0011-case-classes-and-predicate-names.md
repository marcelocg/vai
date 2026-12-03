# 11. Case classes and predicate names

Status: accepted (2026-12-03). Decided in [Naming conventions and identifier mapping](https://github.com/marcelocg/vai/issues/18).

## Context

ADR 0003 resolves dot paths by naming case, and ADR 0004 treats a single capital letter as an implicit generic parameter, so case is load-bearing. Ruby-style `?`/`!` method names were still open. Diagnostics reverse-map renamed identifiers (ADR 0009), and Rust callers must see sensible names for vai items.

## Decision

- **Case classes**, decided by letters alone and checked in this order:
  1. **Generic parameter:** one uppercase letter plus optional digits. Reserved: it can't name a declared type.
  2. **SCREAMING:** two or more characters, no lowercase, at least one uppercase. A const or static.
  3. **UpperCamel:** starts uppercase and contains a lowercase letter. A type, trait or variant.
  4. **snake:** starts lowercase, starts with `_`, or starts with a letter that has no case. A value, function or module.

  A vai declaration in the wrong class is an error. Foreign unconventional names use the `::` escape.
- **Identifiers** follow Rust's Unicode rules (XID, NFC). Case uses the Unicode properties.
- **Predicate names:** functions and methods may end in `?`; `x?` lowers to `is_x`.
  - The declaration must state `-> bool`.
  - Declaring `is_x` in vai is an error.
  - Calling a foreign `is_x` either way is legal.
  - `ident?(` parses as a predicate name; `?` anywhere else is the try operator.
- **`!` suffixes are rejected.** `name!` stays the macro escape.
- **The vai → Rust name mapping is fixed and injective:** identity, `x?` → `is_x`, and Rust keyword → `r#kw`. Nothing else.

## Considered options

- **No `?` names:** simpler, but loses Ruby's most recognizable idiom, which here also covers every Rust `is_*` API for free.
- **`?` names mapped by appending (`empty_q`) or prefixing:** rejected. Rust callers would see unidiomatic names.
- **`sort!`-style bang methods:** rejected. They clash with the macro escape, and `def mut` already signals mutation.

## Consequences

- `opt.some?()`, `s.empty?()` and `path.dir?()` work on all Rust APIs with no metadata.
- A vai item never exposes a name a Rust author wouldn't write.
- `struct A`, all-caps type names and lowercase type names can't be declared in vai.
