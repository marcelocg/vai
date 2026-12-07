# 07. Control flow

This chapter covers `if`, `case`, patterns, Pattern tests, let-else and loops. Each example is a Corpus case: vai source, then its Generated Rust. A case with only vai source fails in Lowering. If an example and its file in `spec/corpus/` disagree, the file wins.

Every construct here opens with a keyword and closes with `end` (chapter 01). Tail values are covered in chapter 08.

## `if`

`if`, `elsif` and `else` lower to `if`, `else if` and `else`. The condition takes no parentheses.

<!-- corpus: 07-control-flow/if-statements -->
```vai
pub def report(errors: u32, warnings: u32)
  if errors > 0
    println("#{errors} errors")
  elsif warnings > 0
    println("#{warnings} warnings")
  else
    println("clean")
  end
end
```

```rust
pub fn report(errors: u32, warnings: u32) {
    if errors > 0 {
        println!("{errors} errors");
    } else if warnings > 0 {
        println!("{warnings} warnings");
    } else {
        println!("clean");
    }
}
```

An `if` is an expression. As a Tail value or on the right of `=`, the last expression of each branch is its value.

<!-- corpus: 07-control-flow/if-expressions -->
```vai
pub def sign(n: i32) -> &str from static
  if n > 0
    "positive"
  elsif n < 0
    "negative"
  else
    "zero"
  end
end

pub def magnitude(n: i32) -> i32
  size = if n < 0
    -n
  else
    n
  end
  size
end
```

```rust
pub fn sign(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}

pub fn magnitude(n: i32) -> i32 {
    let size = if n < 0 { -n } else { n };
    size
}
```

## `case`

`case x` matches `x` against `in` arms, in order, and lowers to `match`.

- An arm is `in pattern`, with an optional `if` guard.
- A one-line arm puts its value after `then`. Otherwise the body follows on the next lines, and its last expression is the arm's value.
- `|` separates alternatives, and `_` matches anything.

<!-- corpus: 07-control-flow/case-arms -->
```vai
pub def describe(n: i32) -> String
  case n
  in 0 then "zero".to_string()
  in 1 | 2 | 3 then "small".to_string()
  in x if x < 0
    magnitude = -x
    "minus #{magnitude}"
  in _ then "large".to_string()
  end
end
```

```rust
pub fn describe(n: i32) -> String {
    match n {
        0 => "zero".to_string(),
        1 | 2 | 3 => "small".to_string(),
        x if x < 0 => {
            let magnitude = -x;
            format!("minus {magnitude}")
        }
        _ => "large".to_string(),
    }
}
```

A `case` is an expression:

<!-- corpus: 07-control-flow/case-expressions -->
```vai
pub def score(grade: char) -> u32
  points = case grade
  in 'A' then 4
  in 'B' then 3
  in _ then 0
  end
  points * 10
end
```

```rust
pub fn score(grade: char) -> u32 {
    let points = match grade {
        'A' => 4,
        'B' => 3,
        _ => 0,
    };
    points * 10
}
```

> **For Ruby developers:** there is no `case … when`. Arms use `in`.

**Blame span:** the `case` keyword. Here no arm covers negative numbers:

<!-- corpus: 07-control-flow/case-blame -->
```vai
pub def bucket(n: i32) -> u32
  case n # ~ERROR E0004
  in 0 then 0
  in 1.. then 1
  end
end
```

```rust
pub fn bucket(n: i32) -> u32 {
    match n {
        0 => 0,
        1.. => 1,
    }
}
```

Open: a `case` or `if` that isn't used as a value, and `then` after `if` ([#63](https://github.com/marcelocg/vai/issues/63)).

## Patterns

Patterns are Rust's, written with vai paths (chapter 05): variants such as `Shape.Circle(r)`, structs, tuples, slices, literals and ranges. Ranges use vai's spelling (chapter 01).

<!-- corpus: 07-control-flow/patterns -->
```vai
use std.cmp.Ordering

pub enum Shape
  Circle(f64)
  Rect { width: f64, height: f64 }
end

pub struct Point
  pub x: i32
  pub y: i32
end

pub def area(shape: &Shape) -> f64
  case shape
  in Shape.Circle(r) then 3.0 * r * r
  in Shape.Rect { width, height } then width * height
  end
end

pub def on_axis?(p: &Point) -> bool
  case p
  in Point { x: 0, .. } | Point { y: 0, .. } then true
  in _ then false
  end
end

pub def sum_first_two(xs: &[i32]) -> i32
  case xs
  in [a, b, ..] then a + b
  in [a] then *a
  in [] then 0
  end
end

pub def quadrant(pair: (i32, i32)) -> u8
  case pair
  in (0, _) | (_, 0) then 0
  in (1.., 1..) then 1
  in _ then 2
  end
end

pub def word(order: Ordering) -> &str from static
  case order
  in Ordering.Less then "less"
  in Ordering.Equal then "equal"
  in Ordering.Greater then "greater"
  end
end
```

```rust
use std::cmp::Ordering;

pub enum Shape {
    Circle(f64),
    Rect { width: f64, height: f64 },
}

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.0 * r * r,
        Shape::Rect { width, height } => width * height,
    }
}

pub fn is_on_axis(p: &Point) -> bool {
    match p {
        Point { x: 0, .. } | Point { y: 0, .. } => true,
        _ => false,
    }
}

pub fn sum_first_two(xs: &[i32]) -> i32 {
    match xs {
        [a, b, ..] => a + b,
        [a] => *a,
        [] => 0,
    }
}

pub fn quadrant(pair: (i32, i32)) -> u8 {
    match pair {
        (0, _) | (_, 0) => 0,
        (1.., 1..) => 1,
        _ => 2,
    }
}

pub fn word(order: Ordering) -> &'static str {
    match order {
        Ordering::Less => "less",
        Ordering::Equal => "equal",
        Ordering::Greater => "greater",
    }
}
```

`mut`, `ref`, `ref mut` and `&` are Rust's, with edition 2024's binding rules.

<!-- corpus: 07-control-flow/binding-modes -->
```vai
pub def padded(value: Option<Vec<u8>>) -> Vec<u8>
  case value
  in Some(mut bytes)
    bytes.push(0)
    bytes
  in None then Vec.new()
  end
end

pub def length(value: Option<String>) -> usize
  case value
  in Some(ref text) then text.len()
  in None then 0
  end
end

pub def reset(mut slot: Option<u32>) -> Option<u32>
  if slot in Some(ref mut n)
    *n = 0
  end
  slot
end

pub def dot(pairs: &[(i32, i32)]) -> i32
  mut sum = 0
  for &(a, b) in pairs
    sum = sum + a * b
  end
  sum
end
```

```rust
pub fn padded(value: Option<Vec<u8>>) -> Vec<u8> {
    match value {
        Some(mut bytes) => {
            bytes.push(0);
            bytes
        }
        None => Vec::new(),
    }
}

pub fn length(value: Option<String>) -> usize {
    match value {
        Some(ref text) => text.len(),
        None => 0,
    }
}

pub fn reset(mut slot: Option<u32>) -> Option<u32> {
    if let Some(ref mut n) = slot {
        *n = 0;
    }
    slot
}

pub fn dot(pairs: &[(i32, i32)]) -> i32 {
    let mut sum = 0;
    for &(a, b) in pairs {
        sum = sum + a * b;
    }
    sum
}
```

### Binding a matched value

`pattern => name` binds the whole matched value to `name`. It lowers to Rust's `name @ pattern`, because `@` means a field of `self` in vai (chapter 04).

<!-- corpus: 07-control-flow/bind-as -->
```vai
pub def label(n: u32) -> String
  case n
  in 0..9 => digit then "digit #{digit}"
  in _ then n.to_string()
  end
end

pub def small(value: Option<u32>) -> u32
  case value
  in Some(1...10 => n) then n
  in _ then 0
  end
end
```

```rust
pub fn label(n: u32) -> String {
    match n {
        digit @ 0..=9 => format!("digit {digit}"),
        _ => n.to_string(),
    }
}

pub fn small(value: Option<u32>) -> u32 {
    match value {
        Some(n @ 1..10) => n,
        _ => 0,
    }
}
```

**Blame span:** the pattern and its name. Here `whole` and `text` would both own the same `String`:

<!-- corpus: 07-control-flow/bind-as-blame -->
```vai
pub def keep(value: Option<String>) -> usize
  case value
  in Some(text) => whole then text.len() + whole.map_or(0, |w| w.len()) # ~ERROR E0382
  in None then 0
  end
end
```

```rust
pub fn keep(value: Option<String>) -> usize {
    match value {
        whole @ Some(text) => text.len() + whole.map_or(0, |w| w.len()),
        None => 0,
    }
}
```

## Pattern tests

A Pattern test, `expr in pattern`, checks whether a value matches a pattern.

As the condition of `if`, `elsif` or `while`, it lowers to `if let` or `while let`, and its names are bound in the body. Pattern tests and other conditions join with `&&` into a let chain.

<!-- corpus: 07-control-flow/pattern-test-conditions -->
```vai
pub def pick(value: Option<i32>, fallback: Result<i32, String>) -> i32
  if value in Some(x) && x > 3
    x
  elsif fallback in Ok(y)
    y
  else
    0
  end
end

pub def drain(mut stack: Vec<i32>) -> i32
  mut total = 0
  while stack.pop() in Some(top)
    total = total + top
  end
  total
end
```

```rust
pub fn pick(value: Option<i32>, fallback: Result<i32, String>) -> i32 {
    if let Some(x) = value
        && x > 3
    {
        x
    } else if let Ok(y) = fallback {
        y
    } else {
        0
    }
}

pub fn drain(mut stack: Vec<i32>) -> i32 {
    let mut total = 0;
    while let Some(top) = stack.pop() {
        total = total + top;
    }
    total
}
```

Anywhere else, a Pattern test lowers to `matches!` and is a `bool`:

<!-- corpus: 07-control-flow/pattern-test-values -->
```vai
pub def digit?(n: u32) -> bool
  n in 0..9
end

pub def empty_or_none?(value: Option<&str>) -> bool
  value in None | Some("")
end
```

```rust
pub fn is_digit(n: u32) -> bool {
    matches!(n, 0..=9)
}

pub fn is_empty_or_none(value: Option<&str>) -> bool {
    matches!(value, None | Some(""))
}
```

There, it can't bind names (`V0701`), because the names would have no scope:

<!-- corpus: 07-control-flow/pattern-test-binding-outside-condition -->
```vai
pub def found?(value: Option<i32>) -> bool
  value in Some(x) # ~ERROR V0701
end
```

> **For Rust developers:** `for x in xs` is a loop, not a Pattern test.

**Blame span:** the Pattern test. Here a number can't match `Some`:

<!-- corpus: 07-control-flow/pattern-test-blame -->
```vai
pub def first(n: i32) -> i32
  if n in Some(x) # ~ERROR E0308
    x
  else
    0
  end
end
```

```rust
pub fn first(n: i32) -> i32 {
    if let Some(x) = n { x } else { 0 }
}
```

Open: Pattern tests under `||`, `!` or parentheses in a condition, and how tightly `in` binds ([#63](https://github.com/marcelocg/vai/issues/63)).

## let-else

`pattern = expr else … end` lowers to Rust's let-else. If the pattern doesn't match, the `else` body runs, and it must leave the block.

<!-- corpus: 07-control-flow/let-else -->
```vai
pub def port(value: Option<u16>) -> u16
  Some(port) = value else
    return 80
  end
  port
end
```

```rust
pub fn port(value: Option<u16>) -> u16 {
    let Some(port) = value else {
        return 80;
    };
    port
}
```

**Blame span:** from `else` to `end`. Here the `else` body doesn't leave the block:

<!-- corpus: 07-control-flow/let-else-blame -->
```vai
pub def port(value: Option<u16>) -> u16
  Some(port) = value else # ~ERROR E0308
    println("no port")
  end
  port
end
```

```rust
pub fn port(value: Option<u16>) -> u16 {
    let Some(port) = value else {
        println!("no port");
    };
    port
}
```

Chapter 03 covers which names a pattern on the left of `=` declares.

## Loops

Loops are Rust's: `for … in`, `while`, `loop`, `break`, `break value` and `continue`. `loop` is an expression whose value comes from `break`.

<!-- corpus: 07-control-flow/loops -->
```vai
pub def first_square_above(limit: u32) -> u32
  mut n = 0
  square = loop
    n = n + 1
    if n * n > limit
      break n * n
    end
  end
  square
end

pub def count_positive(xs: &[i32]) -> usize
  mut count = 0
  mut i = 0
  while i < xs.len()
    i = i + 1
    if xs[i - 1] <= 0
      continue
    end
    count = count + 1
  end
  count
end
```

```rust
pub fn first_square_above(limit: u32) -> u32 {
    let mut n = 0;
    let square = loop {
        n = n + 1;
        if n * n > limit {
            break n * n;
        }
    };
    square
}

pub fn count_positive(xs: &[i32]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < xs.len() {
        i = i + 1;
        if xs[i - 1] <= 0 {
            continue;
        }
        count = count + 1;
    }
    count
}
```

`for x in xs` consumes `xs`. `for x in &xs` and `for x in &mut xs` borrow it. Lowering never adds a borrow.

<!-- corpus: 07-control-flow/for-loops -->
```vai
pub def doubled_total(mut xs: Vec<i32>) -> i32
  for x in &mut xs
    *x = *x * 2
  end
  mut total = 0
  for x in &xs
    total = total + x
  end
  for x in xs
    total = total + x
  end
  total
end
```

```rust
pub fn doubled_total(mut xs: Vec<i32>) -> i32 {
    for x in &mut xs {
        *x = *x * 2;
    }
    let mut total = 0;
    for x in &xs {
        total = total + x;
    }
    for x in xs {
        total = total + x;
    }
    total
}
```

<!-- corpus: 07-control-flow/for-consumes -->
```vai
pub def total_twice(xs: Vec<i32>) -> i32
  mut total = 0
  for x in xs
    total = total + x
  end
  total + xs.len() as i32 # ~ERROR E0382
end
```

```rust
pub fn total_twice(xs: Vec<i32>) -> i32 {
    let mut total = 0;
    for x in xs {
        total = total + x;
    }
    total + xs.len() as i32
}
```

### Labels

A label is written `'name:` before a loop. `break 'name` and `continue 'name` refer to it.

Open: labelled blocks ([#63](https://github.com/marcelocg/vai/issues/63)).

<!-- corpus: 07-control-flow/labels -->
```vai
pub def find(grid: &[Vec<i32>], target: i32) -> Option<(usize, usize)>
  mut found = None
  'rows: for (i, row) in grid.iter().enumerate()
    for (j, cell) in row.iter().enumerate()
      if *cell < 0
        continue 'rows
      end
      if *cell == target
        found = Some((i, j))
        break 'rows
      end
    end
  end
  found
end
```

```rust
pub fn find(grid: &[Vec<i32>], target: i32) -> Option<(usize, usize)> {
    let mut found = None;
    'rows: for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell < 0 {
                continue 'rows;
            }
            if *cell == target {
                found = Some((i, j));
                break 'rows;
            }
        }
    }
    found
}
```

> **For Ruby developers:** there is no `next`. Write `continue`. A `next` is an ordinary name:

<!-- corpus: 07-control-flow/no-next -->
```vai
pub def count_positive(xs: &[i32]) -> usize
  mut count = 0
  for x in xs
    if *x <= 0
      next # ~ERROR E0425
    end
    count = count + 1
  end
  count
end
```

```rust
pub fn count_positive(xs: &[i32]) -> usize {
    let mut count = 0;
    for x in xs {
        if *x <= 0 {
            next;
        }
        count = count + 1;
    }
    count
}
```

`return`, `break` and `continue` inside a closure follow Rust's rules (chapter 06).

## vai error codes

| Code | Error |
|---|---|
| `V0701` | A Pattern test that binds names outside an `if`, `elsif` or `while` condition |
