# 04. References

References and borrowing are Rust's. For lifetimes, vai adds the `from` clause and the Implicit lifetime, and keeps Rust's `'a` syntax for everything else. Lifetimes appear only in signatures and type definitions, never in function bodies.

Receiver modes, which say how a method borrows `self`, are covered in chapter 02.

## Borrowing

`&T`, `&mut T`, `&x`, `&mut x` and `*x` are written as in Rust.

<!-- corpus: 04-references/references -->
```vai
pub def total(scores: &[u32]) -> u32
  scores.iter().sum()
end

pub def double(score: &mut u32)
  *score *= 2
end

pub def final_total() -> u32
  mut scores = vec(70, 20)
  double(&mut scores[0])
  total(&scores)
end
```

```rust
pub fn total(scores: &[u32]) -> u32 {
    scores.iter().sum()
}

pub fn double(score: &mut u32) {
    *score *= 2;
}

pub fn final_total() -> u32 {
    let mut scores = vec![70, 20];
    double(&mut scores[0]);
    total(&scores)
}
```

vai never adds a borrow. An argument is passed as written:

<!-- corpus: 04-references/no-automatic-borrow -->
```vai
pub def total(scores: &[u32]) -> u32
  scores.iter().sum()
end

pub def final_total(scores: Vec<u32>) -> u32
  total(scores) # ~ERROR E0308
end
```

```rust
pub fn total(scores: &[u32]) -> u32 {
    scores.iter().sum()
}

pub fn final_total(scores: Vec<u32>) -> u32 {
    total(scores)
}
```

The borrow checker is rustc's, and its errors point at vai source:

<!-- corpus: 04-references/conflicting-borrows -->
```vai
pub def first_after_push(mut scores: Vec<u32>) -> u32
  first = &scores[0]
  scores.push(10) # ~ERROR E0502
  *first
end
```

```rust
pub fn first_after_push(mut scores: Vec<u32>) -> u32 {
    let first = &scores[0];
    scores.push(10);
    *first
}
```

## Fields of `self`

Inside a method, `@field` means `self.field`. It can be borrowed and assigned like any other field. Method calls on the receiver are written `self.m()`.

<!-- corpus: 04-references/self-fields -->
```vai
pub struct Playlist
  title: String
  songs: Vec<String>
end

impl Playlist
  pub def mut add(song: String)
    @songs.push(song)
    self.announce()
  end

  pub def announce()
    println("#{@title}: #{@songs.len()} songs")
  end

  pub def mut title_mut() -> &mut String from self
    &mut @title
  end
end
```

```rust
pub struct Playlist {
    title: String,
    songs: Vec<String>,
}

impl Playlist {
    pub fn add(&mut self, song: String) {
        self.songs.push(song);
        self.announce();
    }

    pub fn announce(&self) {
        println!("{}: {} songs", self.title, self.songs.len());
    }

    pub fn title_mut<'a>(&'a mut self) -> &'a mut String {
        &mut self.title
    }
}
```

**Blame span:** the `@field` expression. Here a class method has no `self`:

<!-- corpus: 04-references/self-field-without-receiver -->
```vai
pub struct Counter
  pub count: u32
end

impl Counter
  pub def self.starting() -> u32
    @count # ~ERROR E0424
  end
end
```

```rust
pub struct Counter {
    pub count: u32,
}

impl Counter {
    pub fn starting() -> u32 {
        self.count
    }
}
```

## Borrow sources

A `from` clause after the return type names the Borrow source of the result. Lowering turns it into a lifetime.

| Clause | The result borrows from |
|---|---|
| `from x, y` | the named parameters |
| `from self` | the receiver |
| `from static` | nothing: it is `'static` |
| `from @field` | whatever the enclosing type borrows from (its Implicit lifetime) |

With several parameters, the result borrows from all of them. Parameters that aren't named stay independent of the result.

<!-- corpus: 04-references/from-parameters -->
```vai
pub def longer(left: &str, right: &str) -> &str from left, right
  if left.len() > right.len()
    left
  else
    right
  end
end

pub def without_prefix(text: &str, prefix: &str) -> &str from text
  text.strip_prefix(prefix).unwrap_or(text)
end

pub def slot(scores: &mut [u32], index: &usize) -> &mut u32 from scores
  &mut scores[*index]
end
```

```rust
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() > right.len() {
        left
    } else {
        right
    }
}

pub fn without_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

pub fn slot<'a>(scores: &'a mut [u32], index: &usize) -> &'a mut u32 {
    &mut scores[*index]
}
```

In a method, the result can borrow from the receiver, from a parameter, or from neither:

<!-- corpus: 04-references/from-self-and-static -->
```vai
pub struct User
  name: String
end

impl User
  pub def name() -> &str from self
    &@name
  end

  pub def without_name(text: &str) -> &str from text
    text.strip_prefix(@name.as_str()).unwrap_or(text)
  end

  pub def role() -> &str from static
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

    pub fn without_name<'a>(&self, text: &'a str) -> &'a str {
        text.strip_prefix(self.name.as_str()).unwrap_or(text)
    }

    pub fn role(&self) -> &'static str {
        "user"
    }
}
```

`from @field` ties the result to the data behind the type, not to the borrow of `self`. This is why `first_two` can keep `first` while it calls `next_word` again:

<!-- corpus: 04-references/from-field -->
```vai
pub struct Lexer
  src: &str
end

impl Lexer
  pub def mut next_word() -> Option<&str> from @src
    word, rest = @src.split_once(' ')?
    @src = rest
    Some(word)
  end
end

pub def first_two(text: &str) -> Option<(&str, &str)> from text
  mut lexer = Lexer { src: text }
  first = lexer.next_word()?
  second = lexer.next_word()?
  Some((first, second))
end
```

```rust
pub struct Lexer<'a> {
    src: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn next_word(&mut self) -> Option<&'a str> {
        let (word, rest) = self.src.split_once(' ')?;
        self.src = rest;
        Some(word)
    }
}

pub fn first_two<'a>(text: &'a str) -> Option<(&'a str, &'a str)> {
    let mut lexer = Lexer { src: text };
    let first = lexer.next_word()?;
    let second = lexer.next_word()?;
    Some((first, second))
}
```

The lifetime goes on the outermost references of each named parameter and of the return type. References inside those are not named, so this signature is incomplete:

<!-- corpus: 04-references/from-names-outermost-references -->
```vai
pub def tail(rows: &[&str]) -> &[&str] from rows # ~ERROR E0106
  &rows[1..]
end
```

```rust
pub fn tail<'a>(rows: &'a [&str]) -> &'a [&str] {
    &rows[1..]
}
```

Write such signatures with explicit lifetimes:

<!-- corpus: 04-references/inner-references -->
```vai
pub def tail<'a, 'b>(rows: &'a [&'b str]) -> &'a [&'b str]
  &rows[1..]
end
```

```rust
pub fn tail<'a, 'b>(rows: &'a [&'b str]) -> &'a [&'b str] {
    &rows[1..]
}
```

**Blame span:** the `from` clause. Here the impl borrows from a different parameter than the trait does:

<!-- corpus: 04-references/from-blame -->
```vai
pub trait Choose
  required def choose(left: &str, right: &str) -> &str from left
end

pub struct Chooser
  pub count: u32
end

impl Choose for Chooser
  def choose(_left: &str, right: &str) -> &str from right # ~ERROR
    right
  end
end
```

```rust
pub trait Choose {
    fn choose<'a>(&self, left: &'a str, right: &str) -> &'a str;
}

pub struct Chooser {
    pub count: u32,
}

impl Choose for Chooser {
    fn choose<'a>(&self, _left: &str, right: &'a str) -> &'a str {
        right
    }
}
```

Only `def` has a `from` clause. Rust infers the lifetimes of closure results (chapter 06).

Open: whether `from` is required when Rust's elision already picks the source ([#42](https://github.com/marcelocg/vai/issues/42)), and sources that have no lifetime, mixed sources and unknown names ([#58](https://github.com/marcelocg/vai/issues/58)).

## Implicit lifetimes

A struct or enum with unannotated reference fields or payloads gets one Implicit lifetime, shared by all of them.

<!-- corpus: 04-references/implicit-lifetime -->
```vai
pub struct Selection<T>
  pub item: &T
  pub label: &str
end

pub enum Edit
  Insert { at: usize, text: &str }
  Remove(&str)
  Clear
end
```

```rust
pub struct Selection<'a, T> {
    pub item: &'a T,
    pub label: &'a str,
}

pub enum Edit<'a> {
    Insert { at: usize, text: &'a str },
    Remove(&'a str),
    Clear,
}
```

Code that uses such a type doesn't mention the lifetime. Generated Rust always shows it: as the lifetime from the `from` clause, or as `'_`. The same goes for lifetimes that a type declares explicitly, such as those of `Search`.

<!-- corpus: 04-references/elided-lifetimes -->
```vai
pub struct Parser
  pub src: &str
end

pub struct Search<'a, 'b>
  pub text: &'a str
  pub pattern: &'b str
end

impl Parser
  pub def done?() -> bool
    @src.empty?()
  end
end

pub def remaining(parser: &Parser) -> usize
  parser.src.len()
end

pub def found?(search: &Search) -> bool
  search.text.contains(search.pattern)
end

pub def parse(text: &str) -> Parser from text
  Parser { src: text }
end
```

```rust
pub struct Parser<'a> {
    pub src: &'a str,
}

pub struct Search<'a, 'b> {
    pub text: &'a str,
    pub pattern: &'b str,
}

impl Parser<'_> {
    pub fn is_done(&self) -> bool {
        self.src.is_empty()
    }
}

pub fn remaining(parser: &Parser<'_>) -> usize {
    parser.src.len()
}

pub fn is_found(search: &Search<'_, '_>) -> bool {
    search.text.contains(search.pattern)
}

pub fn parse<'a>(text: &'a str) -> Parser<'a> {
    Parser { src: text }
}
```

**Blame span:** the `&` in the type definition, or the type's name where the type is used. Here Rust doesn't allow `'_` in an associated type:

<!-- corpus: 04-references/implicit-lifetime-blame -->
```vai
pub struct Line
  pub text: &str
end

pub struct Printer
  pub width: usize
end

impl Iterator for Printer
  type Item = Line # ~ERROR E0637

  def mut next() -> Option<Self.Item>
    None
  end
end
```

```rust
pub struct Line<'a> {
    pub text: &'a str,
}

pub struct Printer {
    pub width: usize,
}

impl Iterator for Printer {
    type Item = Line<'_>;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}
```

Open: types that contain a borrowing type and types from other files ([#41](https://github.com/marcelocg/vai/issues/41)), and nested references, partly annotated types and naming the Implicit lifetime ([#57](https://github.com/marcelocg/vai/issues/57)).

## Explicit lifetimes

Rust's `'a` syntax is available unchanged wherever `from` and Implicit lifetimes aren't enough.

A type with two or more distinct lifetimes:

<!-- corpus: 04-references/several-lifetimes -->
```vai
pub struct Search<'a, 'b>
  text: &'a str
  pattern: &'b str
end

impl<'a, 'b> Search<'a, 'b>
  pub def text() -> &'a str
    @text
  end

  pub def pattern() -> &'b str
    @pattern
  end
end
```

```rust
pub struct Search<'a, 'b> {
    text: &'a str,
    pattern: &'b str,
}

impl<'a, 'b> Search<'a, 'b> {
    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn pattern(&self) -> &'b str {
        self.pattern
    }
}
```

Associated types:

<!-- corpus: 04-references/associated-type-lifetimes -->
```vai
pub struct Words<'a>
  pub rest: &'a str
end

impl<'a> Iterator for Words<'a>
  type Item = &'a str

  def mut next() -> Option<&'a str>
    word, rest = @rest.split_once(' ')?
    @rest = rest
    Some(word)
  end
end
```

```rust
pub struct Words<'a> {
    pub rest: &'a str,
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let (word, rest) = self.rest.split_once(' ')?;
        self.rest = rest;
        Some(word)
    }
}
```

Trait objects that borrow:

<!-- corpus: 04-references/dyn-lifetimes -->
```vai
use std.fmt.Display

pub struct Task<'a>
  pub run: Box<dyn Fn() + 'a>
end

pub def boxed<'a>(text: &'a str) -> Box<dyn Display + 'a>
  Box.new(text)
end
```

```rust
use std::fmt::Display;

pub struct Task<'a> {
    pub run: Box<dyn Fn() + 'a>,
}

pub fn boxed<'a>(text: &'a str) -> Box<dyn Display + 'a> {
    Box::new(text)
}
```

Outlives bounds:

<!-- corpus: 04-references/outlives-bounds -->
```vai
use std.fmt.Display

pub def shorten<'a: 'b, 'b>(text: &'a str) -> &'b str
  text
end

pub def erase<T: Display + 'static>(value: T) -> Box<dyn Display>
  Box.new(value)
end
```

```rust
use std::fmt::Display;

pub fn shorten<'a: 'b, 'b>(text: &'a str) -> &'b str {
    text
}

pub fn erase<T: Display + 'static>(value: T) -> Box<dyn Display> {
    Box::new(value)
}
```

`for<'a>` bounds on traits other than `Fn`, `FnMut` and `FnOnce`:

<!-- corpus: 04-references/higher-ranked-bounds -->
```vai
pub def all_zero?<T>(items: &[T]) -> bool where for<'a> &'a T: PartialEq<i32>
  items.iter().all(|item| item == 0)
end
```

```rust
pub fn is_all_zero<T>(items: &[T]) -> bool
where
    for<'a> &'a T: PartialEq<i32>,
{
    items.iter().all(|item| item == 0)
}
```

`use<…>`, which limits what a returned `impl Trait` borrows from:

<!-- corpus: 04-references/precise-capturing -->
```vai
pub def indices(text: &str) -> impl Iterator<Item = usize> + use<>
  0...text.len()
end
```

```rust
pub fn indices(text: &str) -> impl Iterator<Item = usize> + use<> {
    0..text.len()
}
```

### Generic associated types

Rust requires a `where Self: 'a` bound on generic associated types like this one. Lowering adds it.

<!-- corpus: 04-references/generic-associated-types -->
```vai
pub trait View
  type Output<'a>

  required def self.view<'a>(source: &'a Self) -> Self.Output<'a>
end
```

```rust
pub trait View {
    type Output<'a>
    where
        Self: 'a;

    fn view<'a>(source: &'a Self) -> Self::Output<'a>;
}
```

**Blame span:** the `type` declaration. The bound itself is always valid, so no case pins this. When a use of the type doesn't meet the bound, rustc reports the use:

<!-- corpus: 04-references/generic-associated-type-blame -->
```vai
pub trait View
  type Output<'a>

  required def self.view<'a>(source: &'a Self) -> Self.Output<'a>
end

pub struct Cached<V: View>
  pub output: V.Output<'static> # ~ERROR E0310
end
```

```rust
pub trait View {
    type Output<'a>
    where
        Self: 'a;

    fn view<'a>(source: &'a Self) -> Self::Output<'a>;
}

pub struct Cached<V: View> {
    pub output: V::Output<'static>,
}
```

Open: whether the bound is also added where Rust doesn't require it, the bound in impls, and how a method names its receiver's lifetime ([#59](https://github.com/marcelocg/vai/issues/59)).

## vai error codes

This chapter defines none. All its errors come from rustc.
