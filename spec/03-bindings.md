# 3. Bindings

This chapter covers how names get values: declaration, Mutation, Rebinding and destructuring. Each example is a Corpus case: vai source, then its Generated Rust. A case with only vai source fails in Lowering. If an example and its file in `spec/corpus/` disagree, the file wins.

## Declaration

There is no `let`. The first assignment to a name declares a Binding. Bindings are immutable unless declared `mut`. A type annotation is optional.

<!-- corpus: 03-bindings/declarations -->
```vai
pub def volume() -> i64
  width = 3
  depth: i64 = 2
  mut height = 1
  height = height + 4
  width * depth * height
end
```

```rust
pub fn volume() -> i64 {
    let width = 3;
    let depth: i64 = 2;
    let mut height = 1;
    height = height + 4;
    width * depth * height
}
```

A misspelled name therefore declares a new Binding. Rust's unused variable warning catches it:

<!-- corpus: 03-bindings/misspelled-name -->
```vai
pub def clamped(n: i32) -> i32
  mut total = n
  total = total * 2
  if total > 100
    totl = 100 # ~WARN unused_variables
  end
  total
end
```

```rust
pub fn clamped(n: i32) -> i32 {
    let mut total = n;
    total = total * 2;
    if total > 100 {
        let totl = 100;
    }
    total
}
```

## What `=` does

`x = e` depends on the Binding that `x` names at that point:

| `x` is | `x = e` is | Generated Rust |
|---|---|---|
| not bound | a declaration | `let x = e;` |
| a `mut` Binding, from any enclosing scope | a Mutation | `x = e;` |
| an immutable Binding from the same scope | a Rebinding | `let x = e;` |
| an immutable Binding from an outer scope | an error (`V0301`) | |

Scopes are Rust's. Types play no part.

### Mutation

<!-- corpus: 03-bindings/mutation -->
```vai
pub def sum_positive(xs: &[i32]) -> i32
  mut total = 0
  for x in xs
    if *x > 0
      total = total + x
    end
  end
  total
end
```

```rust
pub fn sum_positive(xs: &[i32]) -> i32 {
    let mut total = 0;
    for x in xs {
        if *x > 0 {
            total = total + x;
        }
    }
    total
}
```

Mutation can't change the type:

<!-- corpus: 03-bindings/mutation-keeps-type -->
```vai
pub def print_width(text: &str)
  mut input = text.trim()
  input = input.len() # ~ERROR E0308
  println("#{input}")
end
```

```rust
pub fn print_width(text: &str) {
    let mut input = text.trim();
    input = input.len();
    println!("{input}");
}
```

`mut` is never inferred. As in Rust, calling a mutating method needs a `mut` Binding:

<!-- corpus: 03-bindings/mutating-method -->
```vai
pub def one_item() -> Vec<i32>
  mut items = Vec.new()
  items.push(1)
  items
end
```

```rust
pub fn one_item() -> Vec<i32> {
    let mut items = Vec::new();
    items.push(1);
    items
}
```

<!-- corpus: 03-bindings/mutating-method-without-mut -->
```vai
pub def one_item() -> Vec<i32>
  items = Vec.new()
  items.push(1) # ~ERROR E0596
  items
end
```

```rust
pub fn one_item() -> Vec<i32> {
    let items = Vec::new();
    items.push(1);
    items
}
```

### Rebinding

Rebinding may change the type:

<!-- corpus: 03-bindings/rebinding -->
```vai
pub def width(text: &str) -> usize
  input = text
  input = input.trim()
  input = input.len()
  input
end
```

```rust
pub fn width(text: &str) -> usize {
    let input = text;
    let input = input.trim();
    let input = input.len();
    input
}
```

A parameter or loop Binding is in the same scope as the body it belongs to, so the body can rebind it:

<!-- corpus: 03-bindings/rebinding-parameters -->
```vai
pub def print_all(prefix: &str, names: &[&str])
  prefix = prefix.trim()
  for name in names
    name = name.trim()
    println("#{prefix} #{name}")
  end
end
```

```rust
pub fn print_all(prefix: &str, names: &[&str]) {
    let prefix = prefix.trim();
    for name in names {
        let name = name.trim();
        println!("{prefix} {name}");
    }
}
```

### Immutable Bindings from an outer scope

In Rust, `let total = total + x` inside a loop would shadow `total` and leave the outer one at 0. vai rejects the assignment instead. Declare the outer Binding `mut`.

<!-- corpus: 03-bindings/outer-immutable -->
```vai
pub def sum(xs: &[i32]) -> i32
  total = 0
  for x in xs
    total = total + x # ~ERROR V0301
  end
  total
end
```

Constants (`MAX: u32 = 10`) and statics, described in chapter 02, are immutable Bindings from an outer scope too:

<!-- corpus: 03-bindings/constant-assigned -->
```vai
MAX: u32 = 10

pub def raise_max()
  MAX = 20 # ~ERROR V0301
end
```

### Where a Binding ends

> **For Ruby developers:** a Binding declared inside an `if` or a loop ends with it, as in Rust.

<!-- corpus: 03-bindings/scope-end -->
```vai
pub def label(n: i32) -> &str from static
  if n > 0
    text = "positive"
  end
  text # ~ERROR E0425
end
```

```rust
pub fn label(n: i32) -> &'static str {
    if n > 0 {
        let text = "positive";
    }
    text
}
```

Open: `mut x = e` and `x: T = e` when `x` is already bound, compound assignment (`x += e`), and `=` inside an expression ([#56](https://github.com/marcelocg/vai/issues/56)).

## `mut` on parameters and patterns

Parameters and patterns take `mut` as in Rust.

<!-- corpus: 03-bindings/mut-parameters-and-patterns -->
```vai
pub def doubled(mut buf: Vec<u8>, extra: Vec<u8>) -> Vec<u8>
  for mut x in extra
    x = x * 2
    buf.push(x)
  end
  buf
end
```

```rust
pub fn doubled(mut buf: Vec<u8>, extra: Vec<u8>) -> Vec<u8> {
    for mut x in extra {
        x = x * 2;
        buf.push(x);
    }
    buf
}
```

## Destructuring

The left side of `=` may be a pattern. Chapter 07 describes patterns.

<!-- corpus: 03-bindings/destructuring -->
```vai
pub struct Point
  pub x: i32
  pub y: i32
end

pub def sum(p: Point, pair: (i32, i32), items: [i32; 3]) -> i32
  Point { x, y } = p
  (mut a, b) = pair
  [first, ..] = items
  a = a + b
  x + y + a + first
end
```

```rust
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn sum(p: Point, pair: (i32, i32), items: [i32; 3]) -> i32 {
    let Point { x, y } = p;
    let (mut a, b) = pair;
    let [first, ..] = items;
    a = a + b;
    x + y + a + first
}
```

Multiple assignment, `a, b = e`, is a tuple pattern without the parentheses. Several values on the right form a tuple. `mut a, b = e` makes only `a` mutable.

<!-- corpus: 03-bindings/multiple-assignment -->
```vai
pub def rebound(pair: (i32, i32)) -> i32
  a, b = pair
  a, b = b, a
  a - b
end

pub def mutated(pair: (i32, i32)) -> i32
  mut a, b = pair
  a = a + b
  a
end
```

```rust
pub fn rebound(pair: (i32, i32)) -> i32 {
    let (a, b) = pair;
    let (a, b) = (b, a);
    a - b
}

pub fn mutated(pair: (i32, i32)) -> i32 {
    let (mut a, b) = pair;
    a = a + b;
    a
}
```

The rules for `=` apply to each name. If every name is a `mut` Binding, the assignment is a Mutation:

<!-- corpus: 03-bindings/destructuring-mutation -->
```vai
pub def fibonacci(n: u32) -> u64
  (mut a, mut b) = (0, 1)
  for _ in 0...n
    a, b = b, a + b
  end
  a
end
```

```rust
pub fn fibonacci(n: u32) -> u64 {
    let (mut a, mut b) = (0, 1);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}
```

An immutable Binding from an outer scope is still an error:

<!-- corpus: 03-bindings/destructuring-outer-immutable -->
```vai
pub def fibonacci(n: u32) -> u64
  a, b = 0, 1
  for _ in 0...n
    a, b = b, a + b # ~ERROR V0301
  end
  a
end
```

One `=` can't mutate some names and declare others (`V0302`). Below, `a` is a `mut` Binding and `b` isn't bound:

<!-- corpus: 03-bindings/destructuring-mixed -->
```vai
pub def last_sum(pairs: &[(i32, i32)]) -> i32
  mut a = 0
  for pair in pairs
    a, b = *pair # ~ERROR V0302
    a = a + b
  end
  a
end
```

A pattern that might not match needs an `else`, which makes it a let-else (chapter 07):

<!-- corpus: 03-bindings/refutable-pattern -->
```vai
pub def port(value: Option<u16>) -> u16
  Some(port) = value # ~ERROR E0005
  port
end
```

```rust
pub fn port(value: Option<u16>) -> u16 {
    let Some(port) = value;
    port
}
```

Open: one `=` that declares some names and rebinds others, fields and elements as targets (`xs[i], xs[j] = …`), and a let-else whose names are already bound ([#56](https://github.com/marcelocg/vai/issues/56)).

## Blame spans

| Sugar | Blame span |
|---|---|
| Multiple assignment | the names or values that form the tuple |

<!-- corpus: 03-bindings/multiple-assignment-blame -->
```vai
pub def span(xs: &[usize]) -> usize
  first, last = xs # ~ERROR E0308
    .len()
  last - first
end
```

```rust
pub fn span(xs: &[usize]) -> usize {
    let (first, last) = xs.len();
    last - first
}
```

## vai error codes

| Code | Error |
|---|---|
| `V0301` | Assignment to an immutable Binding from an outer scope |
| `V0302` | One destructuring `=` mutates some names and declares others |
