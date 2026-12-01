# vai

A programming language whose surface syntax draws on Ruby and Elixir, and whose every construct lowers to idiomatic Rust with Rust's semantics unchanged.

## Language

**vai**:
The language itself; Portuguese imperative of "go".
_Avoid_: Vai (capitalised), vai-lang

**vai source**:
Code written in vai, the input to the compiler.

**Generated Rust**:
The Rust code produced from vai source; meant to be readable and idiomatic, not an opaque intermediate.
_Avoid_: output, IR, target code

**Lowering**:
The mapping of one vai construct onto the Generated Rust it stands for.
_Avoid_: transpiling (for a single construct), compiling

**Sugar**:
A vai construct with no direct Rust spelling that still lowers to plain Rust without changing semantics.

**Crate interop**:
Calling any Rust crate from vai source, and consuming vai code from Rust, with no wrapper layer.

**Block**:
A closure passed to a call with `do |args| … end`, in the Ruby sense. Definition bodies (`def … end`) are not Blocks.
_Avoid_: lambda, do-block (for definition bodies)

**Binding**:
A name introduced by assignment, a parameter or a pattern; immutable unless declared `mut`.
_Avoid_: variable (for immutable bindings)

**Rebinding**:
Assigning to an immutable Binding in the same scope, which introduces a new Binding of that name; it may change type.
_Avoid_: reassignment, shadowing (Rust's term for the lowered form)

**Mutation**:
Assigning to, or calling a mutating method on, a `mut` Binding; the value changes in place.

**Receiver mode**:
How an instance method takes its receiver: borrowed (default), `mut` (mutably borrowed), `own` (by value), or none (`def self.x`, a class method).
_Avoid_: self type, self kind

**Borrow source**:
The parameters, field, or `static` that a returned reference borrows from, written with `from`.
_Avoid_: lifetime (for the vai-level concept)

**Implicit lifetime**:
The single lifetime a struct or enum with reference fields receives without the author naming it.

**Dot path**:
A `.`-separated name in vai source whose segments lower to `::` or `.`, depending on scope and naming convention.
_Avoid_: qualified name, namespace path

**Implicit generic parameter**:
An undeclared single capital letter in a function signature or `impl` header, taken to be a generic parameter.
_Avoid_: type variable, auto-generic

**Required method**:
A trait method with no default body, marked `required def`.
_Avoid_: abstract method, callback

**Known macro**:
A std/core Rust macro that vai source calls like a function, without `!`; part of the language spec.
_Avoid_: built-in function, intrinsic

**Tail value**:
The last expression of a function with a declared return type, or of a closure, which becomes the block's result.
_Avoid_: implicit return, last value

**Unit-result function**:
A function whose declared return type is a `Result` with `()` as its success type; its body ends without a value and succeeds implicitly.
_Avoid_: void-result, fallible procedure

**Optional shorthand**:
`T?` in a type position, meaning an `Option` of everything to its left.
_Avoid_: nullable type, maybe type

**Pipe**:
`x |> f(args)`, which passes `x` exactly as written (moved, copied or explicitly borrowed) as the first argument of the call on its right.
_Avoid_: chain, forward application

**Span table**:
The record, produced alongside Generated Rust, of which vai source location each piece of Generated Rust came from.
_Avoid_: source map (unless the format is literally ECMA-426), line table

**Blame span**:
The vai source location that a diagnostic points to when the error falls in code that Sugar synthesized, not code the author wrote.
_Avoid_: fallback span, origin span (origin is any mapping; blame is the synthesized case)
