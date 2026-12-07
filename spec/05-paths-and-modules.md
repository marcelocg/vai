# 05. Paths and modules

This chapter covers Dot paths, `use`, visibility and modules. Each example is a Corpus case: vai source, then its Generated Rust. If an example and its file in `spec/corpus/` disagree, the file wins.

## Dot paths

vai has one `.` for paths, fields and methods. Rust's `::` is not needed in normal code. Lowering reads the first segment of a Dot path and checks these rules in order:

| # | The segment is | It is | `.` lowers to |
|---|---|---|---|
| 1 | a local Binding, a parameter, `self` or `@field` | a value | `.` |
| 2 | `crate`, `super` or `Self` | a path keyword | `::` |
| 3 | an UpperCamel name | a type, trait or variant | `::` |
| 4 | a primitive type name (`i64`, `u8`, `char`, `str`, `f64`, …) | a type | `::` |
| 5 | a SCREAMING name | a const, which is a value | `.` |
| 6 | any other snake name | a module or crate | `::` |
| 7 | the result of a call `(…)` or an index `[…]` | a value | `.` |

After a value, every later `.` is a field or a method:

<!-- corpus: 05-paths-and-modules/values -->
```vai
pub struct Point
  pub x: i32
end

impl Point
  pub def self.origin() -> Point
    Point { x: 0 }
  end

  pub def doubled() -> i32
    self.x * 2 + @x.abs()
  end
end

pub def readings(point: &Point, names: &[String]) -> (i32, usize, usize, i32)
  (point.x.abs(), names[0].trim().len(), String.from("ab").len(), Point.origin().x)
end
```

```rust
pub struct Point {
    pub x: i32,
}

impl Point {
    pub fn origin() -> Point {
        Point { x: 0 }
    }

    pub fn doubled(&self) -> i32 {
        self.x * 2 + self.x.abs()
    }
}

pub fn readings(point: &Point, names: &[String]) -> (i32, usize, usize, i32) {
    (
        point.x.abs(),
        names[0].trim().len(),
        String::from("ab").len(),
        Point::origin().x,
    )
}
```

Types, traits, primitive types and modules lower to Rust paths:

<!-- corpus: 05-paths-and-modules/types-and-modules -->
```vai
use std.cmp.Ordering

pub def stock() -> std.collections.HashMap<String, u32>
  mut stock = std.collections.HashMap.new()
  stock.insert(String.from("apples"), u32.MAX)
  stock
end

pub def earlier?(a: i64, b: i64) -> bool
  a.cmp(&b) == Ordering.Less
end

pub def blank() -> String
  Default.default()
end

pub def letter() -> Option<char>
  char.from_u32(65)
end

pub def circle(radius: f64) -> f64
  std.f64.consts.PI * radius * radius
end

pub def drain(items: &mut Vec<u8>) -> Vec<u8>
  std.mem.take(items)
end
```

```rust
use std::cmp::Ordering;

pub fn stock() -> std::collections::HashMap<String, u32> {
    let mut stock = std::collections::HashMap::new();
    stock.insert(String::from("apples"), u32::MAX);
    stock
}

pub fn is_earlier(a: i64, b: i64) -> bool {
    a.cmp(&b) == Ordering::Less
}

pub fn blank() -> String {
    Default::default()
}

pub fn letter() -> Option<char> {
    char::from_u32(65)
}

pub fn circle(radius: f64) -> f64 {
    std::f64::consts::PI * radius * radius
}

pub fn drain(items: &mut Vec<u8>) -> Vec<u8> {
    std::mem::take(items)
}
```

`crate`, `super` and `Self` start a path:

<!-- corpus: 05-paths-and-modules/path-keywords -->
```vai
pub mod config
  pub LIMIT: u32 = 10

  pub struct Settings
    pub limit: u32
  end

  impl Settings
    pub def self.new() -> Self
      Self { limit: crate.config.LIMIT }
    end

    pub def self.strict() -> Self
      Self.new()
    end
  end

  pub mod defaults
    pub def limit() -> u32
      super.LIMIT
    end
  end
end

pub def settings() -> config.Settings
  config.Settings.strict()
end
```

```rust
pub mod config {
    pub const LIMIT: u32 = 10;

    pub struct Settings {
        pub limit: u32,
    }

    impl Settings {
        pub fn new() -> Self {
            Self {
                limit: crate::config::LIMIT,
            }
        }

        pub fn strict() -> Self {
            Self::new()
        }
    }

    pub mod defaults {
        pub fn limit() -> u32 {
            super::LIMIT
        }
    }
}

pub fn settings() -> config::Settings {
    config::Settings::strict()
}
```

Since Case classes decide how a Dot path is read, declaring a name in the wrong Case class is an error (chapter 01).

Open: how the segments after the first are read, as in `Ordering.Less.reverse()` ([#64](https://github.com/marcelocg/vai/issues/64)). The cases in this chapter continue a path through every segment until a call, an index or `?`, so `super.LIMIT` lowers to `super::LIMIT`.

### The `::` escape

Rust's `::` is still accepted. It is needed when the rules give the wrong reading: a local that shadows a module, or a Rust name outside its Case class. The diagnostic for a wrong reading suggests `::` (chapter 12).

<!-- corpus: 05-paths-and-modules/shadowed-module -->
```vai
use std.fs
use std.io
use std.path.Path

pub def load(fs: &Path) -> io.Result<String>
  fs::read_to_string(fs)
end
```

```rust
use std::fs;
use std::io;
use std::path::Path;

pub fn load(fs: &Path) -> io::Result<String> {
    fs::read_to_string(fs)
}
```

**Blame span:** the Dot path. Here the local `fs` hides the module, so `fs.read_to_string` is a method call on a `&Path`. In `std.mem.clear`, the path is read correctly but names no function:

<!-- corpus: 05-paths-and-modules/dot-path-blame -->
```vai
use std.fs
use std.io
use std.path.Path

pub def load(fs: &Path) -> io.Result<String>
  fs.read_to_string(fs) # ~ERROR E0599
end

pub def empty(a: &mut Vec<u8>)
  std.mem.clear(a) # ~ERROR E0425
end

pub def size(path: &Path) -> io.Result<u64>
  Ok(fs.metadata(path)?.len())
end
```

```rust
use std::fs;
use std::io;
use std::path::Path;

pub fn load(fs: &Path) -> io::Result<String> {
    fs.read_to_string(fs)
}

pub fn empty(a: &mut Vec<u8>) {
    std::mem::clear(a);
}

pub fn size(path: &Path) -> io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}
```

`HTTP` is a type declared in a Rust escape, but its letters make it SCREAMING, so `HTTP.Post` reads as a field of a const. Chapter 01 shows the fix, `HTTP::Post`.

<!-- corpus: 05-paths-and-modules/unconventional-names -->
```vai
pub def post() -> HTTP
  HTTP.Post # ~ERROR E0423
end

rust {
pub enum HTTP {
    Get,
    Post,
}
}
```

```rust
pub fn post() -> HTTP {
    HTTP.Post
}

pub enum HTTP {
    Get,
    Post,
}
```

### Keywords after `.`

After `.`, any word is a name, never a keyword: `range.end`, `u32.from(…)`. A name that is a Rust keyword lowers to a raw identifier (chapter 01), both where it is declared and after `.`. This case assumes `match` is not a vai keyword ([#50](https://github.com/marcelocg/vai/issues/50)).

<!-- corpus: 05-paths-and-modules/keywords-after-dot -->
```vai
use std.ops.Range

pub struct Game
  pub match: u32
end

pub def score(game: &Game, range: Range<u32>) -> u32
  game.match + range.end + u32.from(true)
end
```

```rust
use std::ops::Range;

pub struct Game {
    pub r#match: u32,
}

pub fn score(game: &Game, range: Range<u32>) -> u32 {
    game.r#match + range.end + u32::from(true)
}
```

A vai keyword used as a name anywhere else is written `r#end` (chapter 01). Rust has no raw form of `self`, `super`, `crate` and `Self`, so those can't be names ([#50](https://github.com/marcelocg/vai/issues/50)).

## `use`

`use` takes a Dot path and lowers 1:1. It supports groups `{…}`, globs `.*`, renames with `as`, `as _`, and `pub use`.

<!-- corpus: 05-paths-and-modules/use-declarations -->
```vai
use std.collections.{HashMap, HashSet}
use std.cmp.Ordering.*
use std.fmt.Display as Show
use std.fmt.Write as _

mod shapes
  pub struct Square
    pub side: u32
  end
end

pub use shapes.Square

pub def count(words: &[String]) -> HashMap<String, usize>
  mut counts = HashMap.new()
  for word in words
    *counts.entry(word.clone()).or_insert(0) += 1
  end
  counts
end

pub def unique(words: &[String]) -> usize
  words.iter().collect<HashSet<_>>().len()
end

pub def smaller?(a: &Square, b: &Square) -> bool
  a.side.cmp(&b.side) == Less
end

pub def render(value: impl Show) -> String
  mut out = String.new()
  write(out, "[#{value}]").unwrap()
  out
end
```

```rust
use std::collections::{HashMap, HashSet};
use std::cmp::Ordering::*;
use std::fmt::Display as Show;
use std::fmt::Write as _;

mod shapes {
    pub struct Square {
        pub side: u32,
    }
}

pub use shapes::Square;

pub fn count(words: &[String]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in words {
        *counts.entry(word.clone()).or_insert(0) += 1;
    }
    counts
}

pub fn unique(words: &[String]) -> usize {
    words.iter().collect::<HashSet<_>>().len()
}

pub fn is_smaller(a: &Square, b: &Square) -> bool {
    a.side.cmp(&b.side) == Less
}

pub fn render(value: impl Show) -> String {
    let mut out = String::new();
    write!(out, "[{value}]").unwrap();
    out
}
```

## Visibility

Visibility is Rust's. Items and fields are private by default. `pub`, `pub(crate)` and `pub(super)` go before the item or field.

<!-- corpus: 05-paths-and-modules/visibility -->
```vai
pub struct Account
  pub owner: String
  pub(crate) id: u64
  balance: i64
end

impl Account
  pub def self.open(owner: String) -> Account
    Account { owner, id: 1, balance: 0 }
  end

  pub def balance() -> i64
    @balance
  end
end

mod audit
  pub(super) def check(account: &super.Account) -> bool
    account.id > 0
  end
end

pub def valid?(account: &Account) -> bool
  audit.check(account)
end
```

```rust
pub struct Account {
    pub owner: String,
    pub(crate) id: u64,
    balance: i64,
}

impl Account {
    pub fn open(owner: String) -> Account {
        Account {
            owner,
            id: 1,
            balance: 0,
        }
    }

    pub fn balance(&self) -> i64 {
        self.balance
    }
}

mod audit {
    pub(super) fn check(account: &super::Account) -> bool {
        account.id > 0
    }
}

pub fn is_valid(account: &Account) -> bool {
    audit::check(account)
}
```

Using a private item or field is rustc's error:

<!-- corpus: 05-paths-and-modules/private-field -->
```vai
mod vault
  pub struct Safe
    code: u32
  end

  pub def safe() -> Safe
    Safe { code: 1234 }
  end
end

pub def peek() -> u32
  vault.safe().code # ~ERROR E0616
end
```

```rust
mod vault {
    pub struct Safe {
        code: u32,
    }

    pub fn safe() -> Safe {
        Safe { code: 1234 }
    }
}

pub fn peek() -> u32 {
    vault::safe().code
}
```

## Modules

An inline module is written `mod name … end`. Attributes go before it like before any item, and inner attributes `@!name(args)` go inside it (chapter 01).

<!-- corpus: 05-paths-and-modules/inline-modules -->
```vai
pub mod geometry
  pub mod units
    pub def to_cm(meters: f64) -> f64
      meters * 100.0
    end
  end

  pub def area_cm(width: f64, height: f64) -> f64
    units.to_cm(width) * units.to_cm(height)
  end
end
```

```rust
pub mod geometry {
    pub mod units {
        pub fn to_cm(meters: f64) -> f64 {
            meters * 100.0
        }
    }

    pub fn area_cm(width: f64, height: f64) -> f64 {
        units::to_cm(width) * units::to_cm(height)
    }
}
```

A file `foo.vai` is the module `foo`, found from the directory tree with no `mod foo` declaration. A directory `foo/` holds the modules inside `foo`, and a sibling `foo.vai` is the body of `foo`. Lowering never writes the `mod` lines. Module glue adds them (chapter 11).

The case below shows the Staged package. Where Module glue puts its `mod` lines, and how a file module is made `pub`, is undecided ([#65](https://github.com/marcelocg/vai/issues/65)). This case assumes the `mod` lines are private and come first. How a multi-file case is shown inline is also provisional ([#66](https://github.com/marcelocg/vai/issues/66)).

<!-- corpus: 05-paths-and-modules/file-modules -->
`src/lib.vai`:

```vai
pub use shapes.{area, square}
```

`src/shapes.vai`:

```vai
pub use circle.area

pub def square(side: f64) -> f64
  side * side
end
```

`src/shapes/circle.vai`:

```vai
pub def area(radius: f64) -> f64
  std.f64.consts.PI * radius * radius
end
```

`expected/src/lib.rs`:

```rust
mod shapes;

pub use shapes::{area, square};
```

`expected/src/shapes.rs`:

```rust
mod circle;

pub use circle::area;

pub fn square(side: f64) -> f64 {
    side * side
}
```

`expected/src/shapes/circle.rs`:

```rust
pub fn area(radius: f64) -> f64 {
    std::f64::consts::PI * radius * radius
}
```
<!-- /corpus -->

Root stubs, and a `.vai` file next to a `.rs` file of the same name, are covered in chapter 11.

## Blame spans

| Sugar | Blame span |
|---|---|
| Dot path | the Dot path |

## vai error codes

This chapter defines none.
