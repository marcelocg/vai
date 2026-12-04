# 1. Lexical structure

This chapter covers comments, attributes, names and literals. Each example is a Corpus case: vai source, then its Generated Rust. A case with only vai source fails in Lowering. If an example and its file in `spec/corpus/` disagree, the file wins.

## Comments

`#` starts a comment that runs to the end of the line. Its text is never read as vai.

<!-- corpus: 01-lexical/comment-text-is-ignored -->
```vai
# A comment may hold anything: :ok, 'text', "an unterminated string
pub def status() -> &str from static
  :ok # ~ERROR V0105
end
```

`##` documents the item that follows, and `##!` documents the enclosing module. They lower to `///` and `//!`.

<!-- corpus: 01-lexical/doc-comments -->
```vai
pub mod greetings
  ##! Greets people.

  ## Returns the greeting.
  pub def greeting() -> &str from static
    "hello"
  end
end
```

```rust
pub mod greetings {
    //! Greets people.

    /// Returns the greeting.
    pub fn greeting() -> &'static str {
        "hello"
    }
}
```

Open: whether plain comments appear in Generated Rust, and what `###` means ([#44](https://github.com/marcelocg/vai/issues/44)).

## Attributes

An attribute is `@name` or `@name(args)`, on the line before an item or field. An inner attribute, which applies to the enclosing module, is `@!name(args)`. Crate-level ones go in the Root stub, not in vai source.

- The name is a Dot path: `@rustfmt.skip`.
- The arguments are Rust tokens, copied unchanged. Paths inside them use `::`.
- `@name` is an attribute only at item level: in module, struct, enum, trait and `impl` bodies. Inside a function body, `@name` is the field `self.name`.

<!-- corpus: 01-lexical/attributes -->
```vai
mod counter
  @!allow(dead_code)

  @derive(Debug, Clone, std::default::Default)
  struct Counter
    @doc(hidden)
    count: u32
  end

  impl Counter
    @rustfmt.skip
    @must_use
    def value() -> u32
      @count
    end
  end
end
```

```rust
mod counter {
    #![allow(dead_code)]

    #[derive(Debug, Clone, std::default::Default)]
    struct Counter {
        #[doc(hidden)]
        count: u32,
    }

    impl Counter {
        #[rustfmt::skip]
        #[must_use]
        fn value(&self) -> u32 {
            self.count
        }
    }
}
```

Open: the `#[name = value]` form ([#53](https://github.com/marcelocg/vai/issues/53)).

## Identifiers

Identifiers follow Rust's Unicode rules: XID characters, normalized to NFC. `_` and a leading underscore mean the same as in Rust.

<!-- corpus: 01-lexical/unicode-identifiers -->
```vai
pub def área(größe: i32, 名: i32) -> i32
  _unused = 0
  größe * 名
end
```

```rust
pub fn área(größe: i32, 名: i32) -> i32 {
    let _unused = 0;
    größe * 名
}
```

Two spellings with the same NFC form are one name. Below, the second line of the body writes `é` on its left side as `e` plus a combining accent (U+0301). It still mutates `café`.

<!-- corpus: 01-lexical/identifiers-compare-as-nfc -->
```vai
pub def price() -> i32
  mut café = 1
  café = café + 1
  café
end
```

```rust
pub fn price() -> i32 {
    let mut café = 1;
    café = café + 1;
    café
}
```

### Names in Generated Rust

A vai name maps to a Rust name in one of three ways, and no two names declared in vai map to the same Rust name:

| vai name | Rust name |
|---|---|
| a Predicate name `x?` | `is_x` |
| a Rust keyword, such as `let` | `r#let` |
| any other name | unchanged |

A vai keyword used as a name is written with `r#`. After a `.`, any word is a name and needs no `r#`.

<!-- corpus: 01-lexical/keyword-names -->
```vai
use std.ops.Range

pub def shifted_end(let: usize, r: Range<usize>) -> usize
  r#end = r.end
  r#end + let
end
```

```rust
use std::ops::Range;

pub fn shifted_end(r#let: usize, r: Range<usize>) -> usize {
    let end = r.end;
    end + r#let
}
```

Open: the list of vai keywords ([#50](https://github.com/marcelocg/vai/issues/50)).

### Case classes

Every name belongs to a Case class, decided by its letters alone. The first matching row applies:

| Case class | Letters | Names |
|---|---|---|
| Generic parameter | one uppercase letter, then optional digits | a generic parameter |
| SCREAMING | two or more characters, at least one uppercase, none lowercase | a const or static |
| UpperCamel | starts uppercase, contains a lowercase letter | a type, trait or variant |
| snake | starts lowercase, with `_`, or with a letter that has no case | a value, function or module |

Uppercase and lowercase are the Unicode properties.

<!-- corpus: 01-lexical/case-classes -->
```vai
pub MAX_RETRIES: u32 = 3

pub struct HTTPServer
  pub port: u16
end

pub def identity(value: T1) -> T1
  value
end
```

```rust
pub const MAX_RETRIES: u32 = 3;

pub struct HTTPServer {
    pub port: u16,
}

pub fn identity<T1>(value: T1) -> T1 {
    value
}
```

Declaring a name in the wrong class is an error (`V0101`). This rules out types named `A` or `IO`.

<!-- corpus: 01-lexical/wrong-case-class -->
```vai
pub MaxRetries: u32 = 3 # ~ERROR V0101

pub struct A # ~ERROR V0101
  pub x: i32
end

pub struct IO # ~ERROR V0101
  pub x: i32
end

pub struct point # ~ERROR V0101
  pub x: i32
end

pub def Area() -> i32 # ~ERROR V0101
  0
end
```

Rust code may have names that break these rules. Reach them with a `::` path. `IO` below is a type declared in a Rust escape, but its letters make it SCREAMING, so `IO.new()` would be a method call on a const.

<!-- corpus: 01-lexical/foreign-unconventional-name -->
```vai
pub def open() -> IO
  IO::new()
end

rust {
pub struct IO;

impl IO {
    pub fn new() -> IO {
        IO
    }
}
}
```

```rust
pub fn open() -> IO {
    IO::new()
}

pub struct IO;

impl IO {
    pub fn new() -> IO {
        IO
    }
}
```

### Predicate names

A function or method name may end in `?`. `x?` lowers to `is_x`, so `items.empty?()` calls Rust's `is_empty`. Calling a Rust `is_x` by its own name is also legal.

<!-- corpus: 01-lexical/predicate-names -->
```vai
pub struct Queue
  items: Vec<i32>
end

impl Queue
  pub def empty?() -> bool
    @items.empty?()
  end

  pub def idle?() -> bool
    @items.is_empty()
  end
end
```

```rust
pub struct Queue {
    items: Vec<i32>,
}

impl Queue {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn is_idle(&self) -> bool {
        self.items.is_empty()
    }
}
```

`name?` directly followed by `(` is a Predicate name. Any other `?` in an expression is the try operator.

<!-- corpus: 01-lexical/predicate-or-try -->
```vai
use std.num.ParseIntError

pub def even?(n: i32) -> bool
  n % 2 == 0
end

pub def parse_even(text: &str) -> Result<bool, ParseIntError>
  n: i32 = text.parse()?
  Ok(even?(n))
end
```

```rust
use std::num::ParseIntError;

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

pub fn parse_even(text: &str) -> Result<bool, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(is_even(n))
}
```

The declaration must say `-> bool` (`V0102`).

<!-- corpus: 01-lexical/predicate-without-bool -->
```vai
pub def ready?() -> i32 # ~ERROR V0102
  1
end

pub def done?() # ~ERROR V0102
end
```

A vai function or method can't be declared as `is_x`. Declare `x?` instead (`V0103`).

<!-- corpus: 01-lexical/declared-is-prefix -->
```vai
pub def is_ready() -> bool # ~ERROR V0103
  true
end
```

Names can't end in `!` (`V0104`). `name!(…)` is always a macro call.

<!-- corpus: 01-lexical/macro-escape -->
```vai
pub def greet()
  println!("hello")
end
```

```rust
pub fn greet() {
    println!("hello");
}
```

<!-- corpus: 01-lexical/bang-name -->
```vai
pub def sort!(items: &mut Vec<i32>) # ~ERROR V0104
  items.sort()
end
```

Open: Predicate names with no `(` after them, and names starting with a titlecase letter ([#52](https://github.com/marcelocg/vai/issues/52)).

## Literals

A literal's Rust type follows from its spelling.

### Text

A plain `"…"` literal is a `&'static str`. Char, byte, byte string, C string and raw string literals, and escapes, are Rust's. Raw strings have no placeholders.

<!-- corpus: 01-lexical/text-literals -->
```vai
use std.ffi.CStr

pub def letter() -> char
  '\u{e9}'
end

pub def byte() -> u8
  b'a'
end

pub def bytes() -> &[u8; 3] from static
  b"vai"
end

pub def c_string() -> &CStr from static
  c"vai"
end

pub def quoted() -> &str from static
  r#"say "go""#
end

pub def raw() -> &str from static
  r"C:\dir #{not_a_placeholder}"
end
```

```rust
use std::ffi::CStr;

pub fn letter() -> char {
    '\u{e9}'
}

pub fn byte() -> u8 {
    b'a'
}

pub fn bytes() -> &'static [u8; 3] {
    b"vai"
}

pub fn c_string() -> &'static CStr {
    c"vai"
}

pub fn quoted() -> &'static str {
    r#"say "go""#
}

pub fn raw() -> &'static str {
    r"C:\dir #{not_a_placeholder}"
}
```

Single quotes hold one character. There are no single-quoted strings (`V0106`).

<!-- corpus: 01-lexical/single-quoted-string -->
```vai
pub def name() -> &str from static
  'vai' # ~ERROR V0106
end
```

Nothing converts a `&str` to a `String` implicitly. Write `.to_string()` or `String.from(…)`.

<!-- corpus: 01-lexical/owned-strings -->
```vai
pub def owned() -> (String, String)
  ("a".to_string(), String.from("b"))
end
```

```rust
pub fn owned() -> (String, String) {
    ("a".to_string(), String::from("b"))
}
```
<!-- corpus: 01-lexical/no-string-conversion -->
```vai
pub def owned() -> String
  "a" # ~ERROR E0308
end
```

```rust
pub fn owned() -> String {
    "a"
}
```

### Interpolated strings

A string containing `#{expr}` is an Interpolated string. It lowers to `format!` and is a `String`.

- A bare identifier becomes an inline argument, `{name}`. Any other expression becomes a positional argument.
- A Rust format spec goes after a colon: `#{price:.2}`, `#{value:?}`.

<!-- corpus: 01-lexical/interpolation -->
```vai
pub def plain() -> &str from static
  "total"
end

pub def line(name: &str, price: f64, match: u32) -> String
  "#{name} (#{match}): #{price:.2} #{name:?} #{price * 1.1:.2}"
end
```

```rust
pub fn plain() -> &'static str {
    "total"
}

pub fn line(name: &str, price: f64, r#match: u32) -> String {
    format!("{name} ({match}): {price:.2} {name:?} {:.2}", price * 1.1)
}
```

`#{…}` is the only placeholder. `{` and `}` are literal characters, and `\#{` is a literal `#{`.

<!-- corpus: 01-lexical/literal-braces -->
```vai
pub def plain() -> &str from static
  "{x} \#{x}"
end

pub def interpolated(x: i32) -> String
  "{x} \#{x} {#{x}}"
end
```

```rust
pub fn plain() -> &'static str {
    "{x} #{x}"
}

pub fn interpolated(x: i32) -> String {
    format!("{{x}} #{{x}} {{{x}}}")
}
```

Inside `println`, `print`, `eprintln`, `format`, `write`, `writeln` and `panic`, which are Known macros, the string becomes the macro's own format string, with no inner `format!`. Braces are literal there too, so `println("{}")` prints `{}`.

<!-- corpus: 01-lexical/interpolation-in-format-macros -->
```vai
use std.fmt.Write

pub def greet(name: &str)
  println("Hi #{name}, you have #{name.len()} letters")
  print("#{name}")
  eprintln("#{name}")
  println("{}")
end

pub def render(out: &mut String, name: &str) -> Result<(), std.fmt.Error>
  write(out, "#{name}")?
  writeln(out, "#{name}")?
end

pub def wrap(name: &str) -> String
  format("<#{name}>")
end

pub def fail(name: &str)
  panic("no #{name}")
end
```

```rust
use std::fmt::Write;

pub fn greet(name: &str) {
    println!("Hi {name}, you have {} letters", name.len());
    print!("{name}");
    eprintln!("{name}");
    println!("{{}}");
}

pub fn render(out: &mut String, name: &str) -> Result<(), std::fmt::Error> {
    write!(out, "{name}")?;
    writeln!(out, "{name}")?;
    Ok(())
}

pub fn wrap(name: &str) -> String {
    format!("<{name}>")
}

pub fn fail(name: &str) {
    panic!("no {name}");
}
```

Open: the other Known macros that take a format string, and colons, quotes or nothing inside a placeholder ([#48](https://github.com/marcelocg/vai/issues/48)).

### Heredocs

A Heredoc is a multi-line string. It starts on the line after `<<~TAG` and ends at a line holding only `TAG`. It follows Ruby's rules:

- The newline before the closing `TAG` is part of the string.
- The indentation of the least-indented line is removed from every line at compile time. Blank lines don't count towards it. A tab advances to the next multiple of 8 columns.
- It may contain escapes and placeholders. With placeholders it is an Interpolated string.
- `<<~'TAG'` opens a raw Heredoc, which has neither escapes nor placeholders.

It lowers to a one-line Rust string.

<!-- corpus: 01-lexical/heredocs -->
```vai
pub def letter() -> &str from static
  <<~TEXT
    Dear reader,

      "Hello"
    Bye
  TEXT
end

pub def greeting(name: &str) -> String
  <<~TEXT
    Hi #{name}
    {#{name.len()}}
  TEXT
end

pub def raw() -> &str from static
  <<~'TEXT'
    C:\new #{name}
  TEXT
end
```

```rust
pub fn letter() -> &'static str {
    "Dear reader,\n\n  \"Hello\"\nBye\n"
}

pub fn greeting(name: &str) -> String {
    format!("Hi {name}\n{{{}}}\n", name.len())
}

pub fn raw() -> &'static str {
    "C:\\new #{name}\n"
}
```

Below, `one` is indented by a tab and `two` by eight spaces.

<!-- corpus: 01-lexical/heredoc-tabs -->
```vai
pub def lines() -> &str from static
  <<~TEXT
	one
        two
          three
  TEXT
end
```

```rust
pub fn lines() -> &'static str {
    "one\ntwo\n  three\n"
}
```

The rest of the line after `<<~TAG` is ordinary code.

<!-- corpus: 01-lexical/code-after-heredoc-tag -->
```vai
pub def letters() -> usize
  <<~TEXT.trim_end().len()
    vai
  TEXT
end

pub def greet(name: &str)
  println(<<~TEXT)
    Hi #{name}
  TEXT
end
```

```rust
pub fn letters() -> usize {
    "vai\n".trim_end().len()
}

pub fn greet(name: &str) {
    println!("Hi {name}\n");
}
```

The body is text, never code.

<!-- corpus: 01-lexical/heredoc-body-is-text -->
```vai
pub def texts()
  plain = <<~TEXT
    :ok and 'text' are not code here
  TEXT
  raw = <<~'TEXT'
    #{:ok} is not a placeholder here
  TEXT
  after = :ok # ~ERROR V0105
end
```

### Numbers, booleans and unit

Numbers use Rust's syntax, suffixes and inference. `true`, `false` and `()` are Rust's.

<!-- corpus: 01-lexical/number-and-bool-literals -->
```vai
pub def literals() -> (u8, i32, i32, i64, f64, bool, ())
  (0xff_u8, 0o17, 0b1010, 1_000i64, 2.5e3, true, ())
end
```

```rust
pub fn literals() -> (u8, i32, i32, i64, f64, bool, ()) {
    (0xff_u8, 0o17, 0b1010, 1_000i64, 2.5e3, true, ())
}
```

There is no `nil`; use `None`. Writing `nil` as an expression or pattern is an error (`V0108`).

<!-- corpus: 01-lexical/no-nil -->
```vai
pub def missing?(value: Option<i32>) -> bool
  case value
  in nil then true # ~ERROR V0108
  in _ then false
  end
end

pub def nothing() -> Option<i32>
  nil # ~ERROR V0108
end
```

### Collections and structs

Arrays, tuples and struct literals are Rust's, including `[value; count]` and `..base`. A `Vec` is written `vec(…)`.

<!-- corpus: 01-lexical/collection-and-struct-literals -->
```vai
pub struct Point
  pub x: i32
  pub y: i32
end

pub def points(y: i32) -> Vec<Point>
  origin = Point { x: 0, y: 0 }
  raised = Point { y, ..origin }
  vec(origin, raised)
end

pub def arrays() -> ([i32; 3], [u8; 4])
  ([1, 2, 3], [0; 4])
end
```

```rust
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn points(y: i32) -> Vec<Point> {
    let origin = Point { x: 0, y: 0 };
    let raised = Point { y, ..origin };
    vec![origin, raised]
}

pub fn arrays() -> ([i32; 3], [u8; 4]) {
    ([1, 2, 3], [0; 4])
}
```

There are no Ruby hash literals (`V0107`).

<!-- corpus: 01-lexical/no-hash-literal -->
```vai
pub def ages()
  ages = { "ana" => 30 } # ~ERROR V0107
end
```

## Ranges

> **For Rust developers:** vai ranges have Ruby's meaning, the reverse of Rust's. `..` includes the end and `...` excludes it.

| vai | Generated Rust |
|---|---|
| `a..b` | `a..=b` |
| `a...b` | `a..b` |
| `a..` or `a...` | `a..` |
| `..b` | `..=b` |
| `...b` | `..b` |

This holds in expressions, slices and patterns. Write index loops as `0...n`: `0..n-1` overflows when `n` is an unsigned zero.

<!-- corpus: 01-lexical/range-expressions -->
```vai
pub def lengths(xs: &[i32]) -> [usize; 6]
  [
    xs[1..2].len(),
    xs[1...2].len(),
    xs[1..].len(),
    xs[1...].len(),
    xs[..2].len(),
    xs[...2].len(),
  ]
end

pub def sum(xs: &[i32]) -> i32
  mut total = 0
  for i in 0...xs.len()
    total = total + xs[i]
  end
  total
end
```

```rust
pub fn lengths(xs: &[i32]) -> [usize; 6] {
    [
        xs[1..=2].len(),
        xs[1..2].len(),
        xs[1..].len(),
        xs[1..].len(),
        xs[..=2].len(),
        xs[..2].len(),
    ]
}

pub fn sum(xs: &[i32]) -> i32 {
    let mut total = 0;
    for i in 0..xs.len() {
        total = total + xs[i];
    }
    total
}
```
<!-- corpus: 01-lexical/range-patterns -->
```vai
pub def band(n: u32) -> &str from static
  case n
  in ...10 then "one digit"
  in 10..99 then "two digits"
  in 100...1000 then "three digits"
  in 1000.. then "more"
  end
end

pub def small?(n: u32) -> bool
  case n
  in ..9 then true
  in 10... then false
  end
end
```

```rust
pub fn band(n: u32) -> &'static str {
    match n {
        ..10 => "one digit",
        10..=99 => "two digits",
        100..1000 => "three digits",
        1000.. => "more",
    }
}

pub fn is_small(n: u32) -> bool {
    match n {
        ..=9 => true,
        10.. => false,
    }
}
```

A `..` that isn't a range keeps Rust's meaning: rest patterns, `..base` and `v[..]`.

<!-- corpus: 01-lexical/dots-that-are-not-ranges -->
```vai
pub struct Point
  pub x: i32
  pub y: i32
end

pub def flat(p: Point) -> Point
  Point { y: 0, ..p }
end

pub def first(xs: &[i32]) -> i32
  case &xs[..]
  in [x, ..] then *x
  in [] then 0
  end
end
```

```rust
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn flat(p: Point) -> Point {
    Point { y: 0, ..p }
}

pub fn first(xs: &[i32]) -> i32 {
    match &xs[..] {
        [x, ..] => *x,
        [] => 0,
    }
}
```

## Reserved: `:ident`

vai has no atoms; use an enum variant. A `:` directly followed by an identifier, where an expression or pattern is expected, is an error (`V0105`).

<!-- corpus: 01-lexical/no-atoms -->
```vai
pub def open?(code: i32) -> bool
  state = :open # ~ERROR V0105
  case state
  in :open then true # ~ERROR V0105
  in _ then false
  end
end
```

Other colons are unaffected: type annotations, struct literal fields, format specs and `::`.

<!-- corpus: 01-lexical/colons-that-are-not-atoms -->
```vai
pub LIMIT:f64 = 1.5

pub struct Point
  pub x:f64
end

pub def show(limit:f64) -> String
  e:f64 = std::f64::consts::E
  p = Point { x:limit }
  "#{e:e} #{p.x}"
end
```

```rust
pub const LIMIT: f64 = 1.5;

pub struct Point {
    pub x: f64,
}

pub fn show(limit: f64) -> String {
    let e: f64 = std::f64::consts::E;
    let p = Point { x: limit };
    format!("{e:e} {}", p.x)
}
```

To write short variant names, import them with `use`. This is the recommended style with `case`.

<!-- corpus: 01-lexical/imported-variants -->
```vai
use Status.*

pub enum Status
  Open
  Closed
end

pub def open?(status: Status) -> bool
  case status
  in Open then true
  in Closed then false
  end
end
```

```rust
use Status::*;

pub enum Status {
    Open,
    Closed,
}

pub fn is_open(status: Status) -> bool {
    match status {
        Open => true,
        Closed => false,
    }
}
```

## Blame spans

Code the author wrote maps to its own location, including the expression inside a placeholder. Errors in the code that Lowering adds go to these Blame spans:

| Sugar | Blame span |
|---|---|
| Interpolated string | the string literal |
| Predicate name | the name |
| Range | the range expression |
| Heredoc | the Heredoc |

<!-- corpus: 01-lexical/interpolation-blame -->
```vai
pub struct Point
  pub x: i32
end

pub def label(count: u32) -> usize
  text: &str = "#{count} items" # ~ERROR E0308
  text.len()
end

pub def show(p: Point) -> String
  "at #{p}" # ~ERROR E0277
end
```

```rust
pub struct Point {
    pub x: i32,
}

pub fn label(count: u32) -> usize {
    let text: &str = format!("{count} items");
    text.len()
}

pub fn show(p: Point) -> String {
    format!("at {p}")
}
```
<!-- corpus: 01-lexical/heredoc-blame -->
```vai
pub def label(count: u32) -> usize
  text: &str = <<~TEXT # ~ERROR E0308
    #{count} items
  TEXT
  text.len()
end
```

```rust
pub fn label(count: u32) -> usize {
    let text: &str = format!("{count} items\n");
    text.len()
}
```
<!-- corpus: 01-lexical/predicate-blame -->
```vai
pub def unnamed?(text: &str) -> bool
  text
    .trim()
    .blank?() # ~ERROR E0599
end
```

```rust
pub fn is_unnamed(text: &str) -> bool {
    text.trim().is_blank()
}
```
<!-- corpus: 01-lexical/range-blame -->
```vai
pub def steps()
  for x in 0.0..1.0 # ~ERROR E0277
    println("#{x}")
  end
end
```

```rust
pub fn steps() {
    for x in 0.0..=1.0 {
        println!("{x}");
    }
}
```

Diagnostics show `is_x` as `x?`, but keep Rust's range spelling (`..=`, `RangeInclusive`).

## vai error codes

These codes are provisional ([#43](https://github.com/marcelocg/vai/issues/43)).

| Code | Error |
|---|---|
| `V0101` | A declared name is in the wrong Case class |
| `V0102` | A Predicate name is declared without `-> bool` |
| `V0103` | A function or method is declared as `is_x` |
| `V0104` | A declared name ends in `!` |
| `V0105` | `:ident` in expression or pattern position |
| `V0106` | A single-quoted string |
| `V0107` | A Ruby hash literal |
| `V0108` | `nil` in expression or pattern position |
