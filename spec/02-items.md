# 02. Items

Items are the declarations that make up a module: functions, structs, enums, traits, impls, consts and statics. An item that has a body opens with its keyword and closes with `end`.

Visibility (`pub`) is covered in chapter 05, Case classes in chapter 01, and Tail values in chapter 08.

## Functions

`def` declares a function and lowers to `fn`. Parameter and return types are written as in Rust. A parameter can be `mut`.

<!-- corpus: 02-items/functions -->
```vai
pub def area(width: f64, height: f64) -> f64
  width * height
end

pub def greet(name: &str)
  println("Hello, #{name}")
end
```

```rust
pub fn area(width: f64, height: f64) -> f64 {
    width * height
}

pub fn greet(name: &str) {
    println!("Hello, {name}");
}
```

## Receiver modes

Methods in `impl` and `trait` bodies don't list `self` as a parameter. The words after `def` give the Receiver mode:

| vai | Generated Rust | The method |
|---|---|---|
| `def status()` | `fn status(&self)` | borrows its receiver |
| `def mut deposit(…)` | `fn deposit(&mut self, …)` | mutably borrows it |
| `def own into_owner()` | `fn into_owner(self)` | takes it by value |
| `def own mut with_bonus(…)` | `fn with_bonus(mut self, …)` | takes it by value and can mutate it |
| `def self.open(…)` | `fn open(…)` | has no receiver (a class method) |

Inside a method, `@field` means `self.field`. Method calls on the receiver are written `self.m()`.

<!-- corpus: 02-items/receiver-modes -->
```vai
pub struct Account
  owner: String
  balance: i64
end

impl Account
  pub def self.open(owner: String) -> Account
    Account { owner, balance: 0 }
  end

  pub def balance() -> i64
    @balance
  end

  pub def mut deposit(amount: i64)
    @balance += amount
  end

  pub def own into_owner() -> String
    @owner
  end

  pub def own mut with_bonus(amount: i64) -> Account
    @balance += amount
    self
  end
end
```

```rust
pub struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    pub fn open(owner: String) -> Account {
        Account { owner, balance: 0 }
    }

    pub fn balance(&self) -> i64 {
        self.balance
    }

    pub fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    pub fn into_owner(self) -> String {
        self.owner
    }

    pub fn with_bonus(mut self, amount: i64) -> Account {
        self.balance += amount;
        self
    }
}
```

**Blame span:** the modifier after `def`, or `def` itself when there is no modifier. Here the trait borrows the receiver and the impl mutably borrows it:

<!-- corpus: 02-items/receiver-mode-mismatch -->
```vai
pub trait Meter
  required def reading() -> u32
end

pub struct Odometer
  pub km: u32
end

impl Meter for Odometer
  def mut reading() -> u32 # ~ERROR E0053
    @km
  end
end
```

```rust
pub trait Meter {
    fn reading(&self) -> u32;
}

pub struct Odometer {
    pub km: u32,
}

impl Meter for Odometer {
    fn reading(&mut self) -> u32 {
        self.km
    }
}
```

## Structs

A struct lists one field per line. Its generic parameters are always declared.

<!-- corpus: 02-items/structs -->
```vai
pub struct Point
  pub x: f64
  pub y: f64
end

pub struct Pair<K, V>
  pub key: K
  pub value: V
end
```

```rust
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub struct Pair<K, V> {
    pub key: K,
    pub value: V,
}
```

Unit structs and tuple structs have no vai spelling yet ([#45](https://github.com/marcelocg/vai/issues/45)).

## Enums

An enum lists one variant per line. Payloads are written as in Rust.

<!-- corpus: 02-items/enums -->
```vai
pub enum Shape
  Empty
  Circle(f64)
  Rect { width: f64, height: f64 }
end
```

```rust
pub enum Shape {
    Empty,
    Circle(f64),
    Rect { width: f64, height: f64 },
}
```

Explicit discriminants have no vai spelling yet ([#45](https://github.com/marcelocg/vai/issues/45)).

## Types that hold references

A struct or enum with unannotated reference fields or payloads gets one Implicit lifetime, shared by all of them. An `impl` header names the type without it.

<!-- corpus: 02-items/implicit-lifetime -->
```vai
pub struct Parser
  pub file: &str
  pub src: &str
end

pub enum Token
  Word(&str)
  Eof
end

impl Parser
  pub def remaining() -> usize
    @src.len()
  end
end
```

```rust
pub struct Parser<'a> {
    pub file: &'a str,
    pub src: &'a str,
}

pub enum Token<'a> {
    Word(&'a str),
    Eof,
}

impl Parser<'_> {
    pub fn remaining(&self) -> usize {
        self.src.len()
    }
}
```

**Blame span:** the `&` in the type definition, or the type's name where the type is used. Here `Accept` requires a `'static` type, which `Parser` isn't because of its Implicit lifetime:

<!-- corpus: 02-items/implicit-lifetime-not-static -->
```vai
pub trait Accept<T: 'static>
end

pub struct Parser
  pub src: &str
end

pub struct Sink
  pub count: u32
end

impl Accept<Parser> for Sink # ~ERROR E0478
end
```

```rust
pub trait Accept<T: 'static> {}

pub struct Parser<'a> {
    pub src: &'a str,
}

pub struct Sink {
    pub count: u32,
}

impl Accept<Parser<'_>> for Sink {}
```

A type that needs two or more distinct lifetimes declares them with Rust's `'a` syntax, which is copied unchanged:

<!-- corpus: 02-items/explicit-lifetimes -->
```vai
pub struct Search<'a, 'b>
  pub text: &'a str
  pub pattern: &'b str
end
```

```rust
pub struct Search<'a, 'b> {
    pub text: &'a str,
    pub pattern: &'b str,
}
```

Types that contain such a type, and types declared in another file, are undecided ([#41](https://github.com/marcelocg/vai/issues/41)).

## Borrow sources

A signature that returns a borrowed value names its Borrow source with `from`, after the return type. Chapter 04 covers references in full.

| Clause | The result borrows from |
|---|---|
| `from x, y` | the named parameters |
| `from self` | the receiver |
| `from static` | nothing: it is `'static` |
| `from @field` | whatever the enclosing type borrows from (its Implicit lifetime) |

Lowering gives all the named sources one lifetime and puts it on their outermost references and on the result.

<!-- corpus: 02-items/borrow-source-parameters -->
```vai
pub struct Parser
  pub src: &str
end

pub def longest(x: &str, y: &str) -> &str from x, y
  if x.len() > y.len()
    x
  else
    y
  end
end

pub def parse(src: &str) -> Parser from src
  Parser { src }
end
```

```rust
pub struct Parser<'a> {
    pub src: &'a str,
}

pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

pub fn parse<'a>(src: &'a str) -> Parser<'a> {
    Parser { src }
}
```

<!-- corpus: 02-items/borrow-source-self-and-static -->
```vai
pub struct User
  name: String
end

impl User
  pub def name() -> &str from self
    &@name
  end

  pub def self.kind() -> &str from static
    "user"
  end
end
```

```rust
pub struct User {
    name: String,
}

impl User {
    pub fn name<'a>(&'a self) -> &'a str {
        &self.name
    }

    pub fn kind() -> &'static str {
        "user"
    }
}
```

With `from @field`, the result can outlive the borrow of `self`:

<!-- corpus: 02-items/borrow-source-field -->
```vai
pub struct Parser
  src: &str
end

impl Parser
  pub def mut take_rest() -> &str from @src
    rest = @src
    @src = ""
    rest
  end
end
```

```rust
pub struct Parser<'a> {
    src: &'a str,
}

impl<'a> Parser<'a> {
    pub fn take_rest(&mut self) -> &'a str {
        let rest = self.src;
        self.src = "";
        rest
    }
}
```

**Blame span:** the `from` clause. Here the trait promises a `'static` result and the impl borrows from `self`:

<!-- corpus: 02-items/borrow-source-mismatch -->
```vai
pub trait Label
  required def label() -> &str from static
end

pub struct User
  pub name: String
end

impl Label for User
  def label() -> &str from self # ~ERROR
    &@name
  end
end
```

```rust
pub trait Label {
    fn label(&self) -> &'static str;
}

pub struct User {
    pub name: String,
}

impl Label for User {
    fn label<'a>(&'a self) -> &'a str {
        &self.name
    }
}
```

Returning a reference that `from` doesn't name is reported on the returned expression instead:

<!-- corpus: 02-items/borrow-source-missing -->
```vai
pub def longest(x: &str, y: &str) -> &str from x
  if x.len() > y.len()
    x
  else
    y # ~ERROR E0621
  end
end
```

```rust
pub fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

ADR 0002 makes `from` mandatory on every function that returns a borrowing value, but later decisions leave it out where Rust's elision already picks the source. Which one holds is undecided ([#42](https://github.com/marcelocg/vai/issues/42)).

## Traits and impls

- `trait Name … end` declares a trait.
- `impl Trait for Type … end` implements it.
- `impl Type … end` adds methods to a type.

A Required method is marked `required def` and has no body and no `end`. A plain `def … end` in a trait is a default method. Trait methods use the same Receiver modes as other methods.

<!-- corpus: 02-items/traits -->
```vai
pub trait Shape
  required def area() -> f64

  def describe() -> String
    format("area #{self.area():.1}")
  end
end

pub struct Square
  pub side: f64
end

impl Shape for Square
  def area() -> f64
    @side * @side
  end
end
```

```rust
pub trait Shape {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("area {:.1}", self.area())
    }
}

pub struct Square {
    pub side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}
```

Leaving out a Required method is rustc's error, reported on the `impl` header:

<!-- corpus: 02-items/required-method-missing -->
```vai
pub trait Shape
  required def area() -> f64
end

pub struct Square
  pub side: f64
end

impl Shape for Square # ~ERROR E0046
end
```

```rust
pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Square {
    pub side: f64,
}

impl Shape for Square {}
```

### Associated types

Associated types and bounds are written as in Rust: `type Item` in the trait, `type Item = u32` in the impl, and `Source<Item = u32>` in a bound.

<!-- corpus: 02-items/associated-types -->
```vai
pub trait Source
  type Item

  required def mut pull() -> Option<Self.Item>
end

pub struct Countdown
  pub left: u32
end

impl Source for Countdown
  type Item = u32

  def mut pull() -> Option<u32>
    if @left == 0
      None
    else
      @left -= 1
      Some(@left)
    end
  end
end

pub def pull_one<S: Source<Item = u32>>(source: &mut S) -> Option<u32>
  source.pull()
end
```

```rust
pub trait Source {
    type Item;

    fn pull(&mut self) -> Option<Self::Item>;
}

pub struct Countdown {
    pub left: u32,
}

impl Source for Countdown {
    type Item = u32;

    fn pull(&mut self) -> Option<u32> {
        if self.left == 0 {
            None
        } else {
            self.left -= 1;
            Some(self.left)
        }
    }
}

pub fn pull_one<S: Source<Item = u32>>(source: &mut S) -> Option<u32> {
    source.pull()
}
```

Associated consts have no vai spelling yet ([#45](https://github.com/marcelocg/vai/issues/45)).

### `impl Trait` and `dyn Trait`

Both are written as in Rust. They are required, because vai can't tell a bare trait name from a type.

<!-- corpus: 02-items/impl-and-dyn-types -->
```vai
use std.fmt.Display

pub def show(value: impl Display) -> String
  value.to_string()
end

pub def boxed(value: i32) -> Box<dyn Display>
  Box.new(value)
end
```

```rust
use std::fmt::Display;

pub fn show(value: impl Display) -> String {
    value.to_string()
}

pub fn boxed(value: i32) -> Box<dyn Display> {
    Box::new(value)
}
```

### Qualified paths

`(Type as Trait).name` lowers to `<Type as Trait>::name`. When a type comes before `as`, it is a qualification, not a cast.

<!-- corpus: 02-items/qualified-paths -->
```vai
pub def first<I: Iterator>(mut items: I) -> Option<(I as Iterator).Item>
  items.next()
end

pub def no_bytes() -> Vec<u8>
  (Vec<u8> as Default).default()
end
```

```rust
pub fn first<I: Iterator>(mut items: I) -> Option<<I as Iterator>::Item> {
    items.next()
}

pub fn no_bytes() -> Vec<u8> {
    <Vec<u8> as Default>::default()
}
```

## Generics

### Implicit generic parameters

In a function signature or an `impl` header, an undeclared single capital letter, optionally followed by digits, is an Implicit generic parameter. Its bounds go in `where`, joined with `+` as in Rust. Methods use the parameters of their `impl` header without declaring them again.

<!-- corpus: 02-items/implicit-generics -->
```vai
use std.fmt.Debug

pub trait Describe
  required def describe() -> String
end

pub struct Wrapper<T>
  pub inner: T
end

impl Wrapper<T>
  pub def own into_inner() -> T
    @inner
  end
end

impl Describe for Wrapper<T> where T: Debug + Clone
  def describe() -> String
    format("#{@inner:?}")
  end
end

pub def largest(a: T, b: T) -> T where T: Ord
  if a > b
    a
  else
    b
  end
end

pub def boxed(value: T1) -> Box<T1>
  Box.new(value)
end
```

```rust
use std::fmt::Debug;

pub trait Describe {
    fn describe(&self) -> String;
}

pub struct Wrapper<T> {
    pub inner: T,
}

impl<T> Wrapper<T> {
    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T> Describe for Wrapper<T>
where
    T: Debug + Clone,
{
    fn describe(&self) -> String {
        format!("{:?}", self.inner)
    }
}

pub fn largest<T>(a: T, b: T) -> T
where
    T: Ord,
{
    if a > b {
        a
    } else {
        b
    }
}

pub fn boxed<T1>(value: T1) -> Box<T1> {
    Box::new(value)
}
```

Type definitions don't have Implicit generic parameters: `struct Wrapper<T>` declares its `T`.

**Blame span:** the first place the letter appears in the signature or header. Here nothing in the `impl` header determines `T`:

<!-- corpus: 02-items/implicit-generic-unconstrained -->
```vai
pub struct Counter
  pub count: u32
end

impl Counter where T: Clone # ~ERROR E0207
  pub def mut reset()
    @count = 0
  end
end
```

```rust
pub struct Counter {
    pub count: u32,
}

impl<T> Counter
where
    T: Clone,
{
    pub fn reset(&mut self) {
        self.count = 0;
    }
}
```

### Explicit generic parameters

Functions and `impl` headers can also declare their parameters, with bounds written inline. Const parameters are declared this way.

<!-- corpus: 02-items/explicit-generics -->
```vai
pub struct Range<T>
  pub low: T
  pub high: T
end

impl<T: Ord> Range<T>
  pub def contains(value: &T) -> bool
    *value >= @low && *value <= @high
  end
end

pub def smallest<T: Ord>(a: T, b: T) -> T
  if a < b
    a
  else
    b
  end
end

pub def zeros<const N: usize>() -> [u8; N]
  [0; N]
end
```

```rust
pub struct Range<T> {
    pub low: T,
    pub high: T,
}

impl<T: Ord> Range<T> {
    pub fn contains(&self, value: &T) -> bool {
        *value >= self.low && *value <= self.high
    }
}

pub fn smallest<T: Ord>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

pub fn zeros<const N: usize>() -> [u8; N] {
    [0; N]
}
```

A real type named `T` needs `::T` or an explicit declaration. How `::T` lowers, and the order in which Implicit generic parameters are declared, are undecided ([#47](https://github.com/marcelocg/vai/issues/47)).

### Generic arguments

Generic arguments are written `<…>` everywhere, including in expressions. vai has no turbofish: Lowering adds the `::` that Rust needs. `>>` closes two lists, as in Rust.

<!-- corpus: 02-items/generic-arguments -->
```vai
pub def port(text: &str) -> u16
  text.parse<u16>().unwrap_or(80)
end

pub def doubled(values: &[i32]) -> Vec<i32>
  values.iter().map(|n| n * 2).collect<Vec<_>>()
end

pub def buffer() -> Vec<u8>
  Vec<u8>.new()
end
```

```rust
pub fn port(text: &str) -> u16 {
    text.parse::<u16>().unwrap_or(80)
}

pub fn doubled(values: &[i32]) -> Vec<i32> {
    values.iter().map(|n| n * 2).collect::<Vec<_>>()
}

pub fn buffer() -> Vec<u8> {
    Vec::<u8>::new()
}
```

In an expression, `name<…>` is a generic argument list when the brackets hold a well-formed list of types and the next token is `(`, `.` or `::`. Otherwise `<` and `>` are comparisons.

One case is ambiguous: `(a < b, c > (d + 1))` reads as generic arguments. Parentheses around the first comparison fix it, as in `compare_next`:

<!-- corpus: 02-items/generic-arguments-vs-comparisons -->
```vai
pub def compare(a: i32, b: i32, c: i32, d: i32) -> (bool, bool)
  (a < b, c > d)
end

pub def compare_next(a: i32, b: i32, c: i32, d: i32) -> (bool, bool)
  ((a < b), c > (d + 1))
end
```

```rust
pub fn compare(a: i32, b: i32, c: i32, d: i32) -> (bool, bool) {
    (a < b, c > d)
}

pub fn compare_next(a: i32, b: i32, c: i32, d: i32) -> (bool, bool) {
    ((a < b), c > (d + 1))
}
```

In call arguments, rustc's `unused_parens` lint objects to those parentheses ([#51](https://github.com/marcelocg/vai/issues/51)).

## Consts

A module-level `NAME: Type = value` is a const. The type is required.

<!-- corpus: 02-items/consts -->
```vai
pub MAX_RETRIES: u32 = 10

pub def exhausted(tries: u32) -> bool
  tries >= MAX_RETRIES
end
```

```rust
pub const MAX_RETRIES: u32 = 10;

pub fn exhausted(tries: u32) -> bool {
    tries >= MAX_RETRIES
}
```

## Statics

`static NAME: Type = value` declares an immutable static. The name must be SCREAMING. The keyword is what tells a static from a const. Use statics for atomics, `LazyLock` and `OnceLock`.

<!-- corpus: 02-items/statics -->
```vai
use std.sync.LazyLock
use std.sync.atomic.{AtomicU32, Ordering}

static HITS: AtomicU32 = AtomicU32.new(0)

pub static GREETING: LazyLock<String> = LazyLock.new(|| String.from("hello"))

pub def record_hit()
  HITS.fetch_add(1, Ordering.Relaxed)
end
```

```rust
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};

static HITS: AtomicU32 = AtomicU32::new(0);

pub static GREETING: LazyLock<String> = LazyLock::new(|| String::from("hello"));

pub fn record_hit() {
    HITS.fetch_add(1, Ordering::Relaxed);
}
```

The name is checked against its Case class:

<!-- corpus: 02-items/static-wrong-case -->
```vai
static limit: u32 = 10 # ~ERROR V0101
```

A static is an immutable binding from an outer scope, so assigning to it is an error:

<!-- corpus: 02-items/static-assigned -->
```vai
static LIMIT: u32 = 10

pub def raise_limit()
  LIMIT = 20 # ~ERROR V0301
end
```

vai has no `static mut`:

<!-- corpus: 02-items/static-mut -->
```vai
static mut HITS: u32 = 0 # ~ERROR V0202
```

A mutable static is declared and used through the Rust escape (chapter 10). So is `thread_local!`.

<!-- corpus: 02-items/static-mut-escape -->
```vai
rust { static mut HITS: u32 = 0; }

pub def record_hit()
  rust { unsafe { HITS += 1 }; }
end
```

```rust
static mut HITS: u32 = 0;

pub fn record_hit() {
    { unsafe { HITS += 1 }; }
}
```

<!-- corpus: 02-items/thread-local-escape -->
```vai
rust { thread_local! { pub static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; } }
```

```rust
thread_local! { pub static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
```

## Attributes

`@name(args)` on the line before an item, field or variant lowers to `#[name(args)]`. `@!name(args)` is an inner attribute and applies to the enclosing module. Attribute names are Dot paths. Arguments are copied verbatim as Rust tokens.

<!-- corpus: 02-items/attributes -->
```vai
@derive(Debug, Clone, Default)
pub enum Level
  @default
  Low
  High
end

pub struct Config
  pub level: Level
  @allow(dead_code)
  secret: String
end

@rustfmt.skip
pub def identity() -> [i32; 4]
  [1, 0, 0, 1]
end

pub mod helpers
  @!allow(dead_code)

  def unused() -> u32
    0
  end
end
```

```rust
#[derive(Debug, Clone, Default)]
pub enum Level {
    #[default]
    Low,
    High,
}

pub struct Config {
    pub level: Level,
    #[allow(dead_code)]
    secret: String,
}

#[rustfmt::skip]
pub fn identity() -> [i32; 4] {
    [1, 0, 0, 1]
}

pub mod helpers {
    #![allow(dead_code)]

    fn unused() -> u32 {
        0
    }
}
```

Inside a function body, `@name` is a field of `self`, never an attribute.

## vai error codes

| Code | Error |
|---|---|
| `V0202` | `static mut` in vai source |

This chapter also uses `V0101` (wrong Case class, chapter 01) and `V0301` (assignment to an immutable binding from an outer scope, chapter 03).
