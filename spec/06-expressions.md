# 06. Expressions

This chapter covers operators, method calls, the Pipe, closures and Interpolated strings used as expressions. Each example is a Corpus case: vai source, then its Generated Rust. A case with only vai source fails in Lowering. If an example and its file in `spec/corpus/` disagree, the file wins.

Literals, Interpolated strings and ranges are spelled as in chapter 01. Calls always take parentheses, including `x.len()` (chapter 01).

## Operators

Rust's operators keep their meaning and their precedence: arithmetic, comparison, `&&`, `||`, `!`, bitwise and shift operators, `as`, unary `-`, `*`, `&` and `&mut`, indexing and postfix `?`. vai adds the Pipe, `|>`, and gives ranges Ruby's meaning (chapter 01).

<!-- corpus: 06-expressions/operators -->
```vai
pub def check(a: i32, b: i32, flags: u8, ok: bool) -> bool
  sum = a + b * 2 - a % 3
  bits = flags & 0b1010 | 1 << 2 ^ flags >> 1
  wide = sum as i64
  !ok || wide > 10 && bits != 0 && -a <= b
end

pub def second(xs: &[i32], text: &str) -> Result<i32, std.num.ParseIntError>
  first: i32 = text.parse()?
  Ok(first + xs[1])
end
```

```rust
pub fn check(a: i32, b: i32, flags: u8, ok: bool) -> bool {
    let sum = a + b * 2 - a % 3;
    let bits = flags & 0b1010 | 1 << 2 ^ flags >> 1;
    let wide = sum as i64;
    !ok || wide > 10 && bits != 0 && -a <= b
}

pub fn second(xs: &[i32], text: &str) -> Result<i32, std::num::ParseIntError> {
    let first: i32 = text.parse()?;
    Ok(first + xs[1])
}
```

## Method calls

`x.m(args)` lowers to `x.m(args)`. Rust's auto-referencing takes the receiver by `&`, by `&mut` or by value, as the method's Receiver mode says (chapter 02). Lowering adds nothing.

<!-- corpus: 06-expressions/method-calls -->
```vai
pub struct Counter
  count: u32
end

impl Counter
  pub def self.new() -> Counter
    Counter { count: 0 }
  end

  pub def get() -> u32
    @count
  end

  pub def mut bump()
    @count = @count + 1
  end

  pub def own finish() -> u32
    @count
  end
end

pub def run() -> u32
  mut counter = Counter.new()
  counter.bump()
  before = counter.get()
  before + counter.finish()
end
```

```rust
pub struct Counter {
    count: u32,
}

impl Counter {
    pub fn new() -> Counter {
        Counter { count: 0 }
    }

    pub fn get(&self) -> u32 {
        self.count
    }

    pub fn bump(&mut self) {
        self.count = self.count + 1;
    }

    pub fn finish(self) -> u32 {
        self.count
    }
}

pub fn run() -> u32 {
    let mut counter = Counter::new();
    counter.bump();
    let before = counter.get();
    before + counter.finish()
}
```

A call that doesn't fit the Receiver mode is an ordinary rustc error. Here `bump` needs a `mut` Binding, and `finish` consumes `counter`:

<!-- corpus: 06-expressions/method-call-receivers -->
```vai
pub struct Counter
  count: u32
end

impl Counter
  pub def self.new() -> Counter
    Counter { count: 0 }
  end

  pub def get() -> u32
    @count
  end

  pub def mut bump()
    @count = @count + 1
  end

  pub def own finish() -> u32
    @count
  end
end

pub def bumped() -> u32
  counter = Counter.new()
  counter.bump() # ~ERROR E0596
  counter.get()
end

pub def finished() -> u32
  counter = Counter.new()
  total = counter.finish()
  total + counter.get() # ~ERROR E0382
end
```

```rust
pub struct Counter {
    count: u32,
}

impl Counter {
    pub fn new() -> Counter {
        Counter { count: 0 }
    }

    pub fn get(&self) -> u32 {
        self.count
    }

    pub fn bump(&mut self) {
        self.count = self.count + 1;
    }

    pub fn finish(self) -> u32 {
        self.count
    }
}

pub fn bumped() -> u32 {
    let counter = Counter::new();
    counter.bump();
    counter.get()
}

pub fn finished() -> u32 {
    let counter = Counter::new();
    let total = counter.finish();
    total + counter.get()
}
```

## The Pipe

A Pipe, `x |> callee(args)`, lowers to `callee(x, args)`: the value on the left becomes the call's first argument. Several Pipes in a row lower to nested calls, with no temporaries, so drop order and temporary lifetimes are Rust's.

The value is passed as written. It is moved or copied, as in `f(x)`. To pass a borrow, write it on the left: `&x |> f()` lowers to `f(&x)`. Lowering never adds `&` or `&mut`.

<!-- corpus: 06-expressions/pipe -->
```vai
pub def double(n: i32) -> i32
  n * 2
end

pub def add(n: i32, m: i32) -> i32
  n + m
end

pub def total(xs: &[i32]) -> i32
  xs.iter().sum()
end

pub def fill(buf: &mut Vec<i32>)
  buf.push(1)
end

pub def run(n: i32) -> i32
  mut buf = Vec.new()
  &mut buf |> fill()
  doubled = n |> double() |> add(3)
  sum = &buf |> total()
  doubled + sum
end
```

```rust
pub fn double(n: i32) -> i32 {
    n * 2
}

pub fn add(n: i32, m: i32) -> i32 {
    n + m
}

pub fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

pub fn fill(buf: &mut Vec<i32>) {
    buf.push(1);
}

pub fn run(n: i32) -> i32 {
    let mut buf = Vec::new();
    fill(&mut buf);
    let doubled = add(double(n), 3);
    let sum = total(&buf);
    doubled + sum
}
```

A moved value can't be used again:

<!-- corpus: 06-expressions/pipe-moves -->
```vai
pub def consume(text: String) -> usize
  text.len()
end

pub def twice(text: String) -> usize
  first = text |> consume()
  first + text.len() # ~ERROR E0382
end
```

```rust
pub fn consume(text: String) -> usize {
    text.len()
}

pub fn twice(text: String) -> usize {
    let first = consume(text);
    first + text.len()
}
```

The callee is a Dot path (chapter 05), so it can be an associated function or a method of another value. `x |> self.helper(y)` lowers to `self.helper(x, y)`.

<!-- corpus: 06-expressions/pipe-callees -->
```vai
pub struct Report
  lines: Vec<String>
end

impl Report
  pub def mut add_line(text: String, indent: usize)
    @lines.push(" ".repeat(indent) + &text)
  end

  pub def mut add(name: &str)
    name |> String.from() |> self.add_line(2)
  end
end
```

```rust
pub struct Report {
    lines: Vec<String>,
}

impl Report {
    pub fn add_line(&mut self, text: String, indent: usize) {
        self.lines.push(" ".repeat(indent) + &text);
    }

    pub fn add(&mut self, name: &str) {
        self.add_line(String::from(name), 2);
    }
}
```

A Known macro follows the same rule: `x |> dbg()` lowers to `dbg!(x)`.

<!-- corpus: 06-expressions/pipe-macros -->
```vai
pub def double(n: i32) -> i32
  n * 2
end

pub def traced(n: i32, ok: bool) -> i32
  ok |> assert()
  n |> dbg() |> double()
end
```

```rust
pub fn double(n: i32) -> i32 {
    n * 2
}

pub fn traced(n: i32, ok: bool) -> i32 {
    assert!(ok);
    double(dbg!(n))
}
```

Macros that take a format string get no special case. Here the piped value becomes the format string, which rustc rejects because it isn't a literal:

<!-- corpus: 06-expressions/pipe-format-macro -->
```vai
pub def show(name: &str)
  name |> println() # ~ERROR
end
```

```rust
pub fn show(name: &str) {
    println!(name);
}
```

### Precedence

`|>` binds looser than unary operators, calls, postfix `?` and arithmetic. It binds tighter than comparison, `&&`, `||`, ranges and `=`. It is left-associative.

<!-- corpus: 06-expressions/pipe-precedence -->
```vai
pub def double(n: i32) -> i32
  n * 2
end

pub def read(path: &str) -> Result<String, String>
  Ok(path.to_uppercase())
end

pub def parse(text: String) -> Result<usize, String>
  Ok(text.len())
end

pub def size(path: &str) -> Result<usize, String>
  Ok(path |> read()? |> parse()?)
end

pub def check(n: i32, limit: i32) -> bool
  -n |> double() > limit && n * 2 |> double() != 0
end

pub def window(lo: i32, hi: i32) -> std.ops.Range<i32>
  lo |> double()...hi
end
```

```rust
pub fn double(n: i32) -> i32 {
    n * 2
}

pub fn read(path: &str) -> Result<String, String> {
    Ok(path.to_uppercase())
}

pub fn parse(text: String) -> Result<usize, String> {
    Ok(text.len())
}

pub fn size(path: &str) -> Result<usize, String> {
    Ok(parse(read(path)?)?)
}

pub fn check(n: i32, limit: i32) -> bool {
    double(-n) > limit && double(n * 2) != 0
}

pub fn window(lo: i32, hi: i32) -> std::ops::Range<i32> {
    double(lo)..hi
}
```

> **For Rust developers:** `n |> double() + 1` doesn't add 1 to the result. `+` binds tighter, so the right-hand side is `double() + 1`, which isn't a call (`V0601`).

Open: where `|>` sits among the shift and bitwise operators, and where the value goes when the call is followed by more than `?`, as in `x |> f().g()` ([#69](https://github.com/marcelocg/vai/issues/69)).

### The right-hand side

The right-hand side must be a call with parentheses: a function, a Dot path or a Known macro, optionally followed by `?`. Anything else is `V0601`:

- a callee with no call, `x |> f`;
- a method of the piped value, `x |> .m()` (write `x.m()`);
- a closure, `x |> |y| y + 1`;
- a `_` placeholder, `x |> add(1, _)`;
- an expression that only starts with a call, `x |> f() + 1`.

<!-- corpus: 06-expressions/pipe-not-a-call -->
```vai
pub def double(n: i32) -> i32
  n * 2
end

pub def add(n: i32, m: i32) -> i32
  n + m
end

pub def not_a_call(n: i32) -> i32
  a = n |> double # ~ERROR V0601
  b = n |> .pow(2) # ~ERROR V0601
  c = n |> |x| x + 1 # ~ERROR V0601
  d = n |> add(1, _) # ~ERROR V0601
  e = n |> double() + 1 # ~ERROR V0601
  a + b + c + d + e
end
```

### Layout

A line that starts with `|>` continues the statement, as a line that starts with `.` does (chapter 01).

<!-- corpus: 06-expressions/pipe-layout -->
```vai
pub def loud(text: String) -> String
  text.to_uppercase()
end

pub def shout(name: &str) -> String
  name
    |> String.from()
    |> loud()
end
```

```rust
pub fn loud(text: String) -> String {
    text.to_uppercase()
}

pub fn shout(name: &str) -> String {
    loud(String::from(name))
}
```

**Blame span:** the whole Pipe, from the value to the end of the call, also when the callee is a Known macro. Here the call returns a `String` where a `usize` is expected:

<!-- corpus: 06-expressions/pipe-blame -->
```vai
pub def loud(text: &str) -> String
  text.to_uppercase()
end

pub def shout(name: &str) -> usize
  name |> loud() # ~ERROR E0308
end
```

```rust
pub fn loud(text: &str) -> String {
    text.to_uppercase()
}

pub fn shout(name: &str) -> usize {
    loud(name)
}
```

## Closures

vai has two closure forms: the Inline closure and the Block. Both are Rust closures, with Rust's capture rules.

### Inline closures

An Inline closure is written as in Rust, `|x| expr` or `|| expr`, and can be used as any expression. Parameter types are optional, as in Rust: `|x: i32|`.

<!-- corpus: 06-expressions/inline-closures -->
```vai
pub def scaled(xs: &[i32], factor: i32) -> Vec<i32>
  scale = |x: &i32| x * factor
  xs.iter().map(scale).collect()
end

pub def answer() -> i32
  make = || 42
  make()
end
```

```rust
pub fn scaled(xs: &[i32], factor: i32) -> Vec<i32> {
    let scale = |x: &i32| x * factor;
    xs.iter().map(scale).collect()
}

pub fn answer() -> i32 {
    let make = || 42;
    make()
}
```

### Blocks

A Block is written `do |x| … end`, or `do … end` with no parameters. Its body lowers to a closure body in braces.

Written after a call, a Block is the call's last argument. When the call has no other arguments, the `()` before `do` is optional.

<!-- corpus: 06-expressions/trailing-blocks -->
```vai
pub def labels(xs: &[i32]) -> Vec<String>
  xs.iter().map do |x|
    doubled = x * 2
    "#{x} -> #{doubled}"
  end
  .collect()
end

pub def total(xs: &[i32]) -> i32
  xs.iter().fold(0) do |acc, x|
    sum = acc + x
    sum
  end
end

pub def evens(xs: &[i32]) -> Vec<i32>
  xs.iter().copied().filter() do |x|
    half = x / 2
    half * 2 == *x
  end.collect()
end
```

```rust
pub fn labels(xs: &[i32]) -> Vec<String> {
    xs.iter()
        .map(|x| {
            let doubled = x * 2;
            format!("{x} -> {doubled}")
        })
        .collect()
}

pub fn total(xs: &[i32]) -> i32 {
    xs.iter().fold(0, |acc, x| {
        let sum = acc + x;
        sum
    })
}

pub fn evens(xs: &[i32]) -> Vec<i32> {
    xs.iter()
        .copied()
        .filter(|x| {
            let half = x / 2;
            half * 2 == *x
        })
        .collect()
}
```

The recommended style after a multi-line Block is `end`, then `.collect()` on the next line. `end.collect()` is also allowed.

A Block can also be used as any expression. Only a Block may declare a return type, after its parameters: `do |x: i32| -> i64 … end`.

<!-- corpus: 06-expressions/block-expressions -->
```vai
pub def squared(n: i32) -> i32
  square = do |x: i32| -> i64
    wide = x as i64
    wide * wide
  end
  report = do
    println("squaring #{n}")
    n
  end
  square(report()) as i32
end
```

```rust
pub fn squared(n: i32) -> i32 {
    let square = |x: i32| -> i64 {
        let wide = x as i64;
        wide * wide
    };
    let report = || {
        println!("squaring {n}");
        n
    };
    square(report()) as i32
}
```

A Block that isn't passed to a call adds nothing but the braces of the closure body, so rustc's errors point at code the author wrote.

An Inline closure with a return type is `V0602`:

<!-- corpus: 06-expressions/inline-closure-return-type -->
```vai
pub def doubler() -> impl Fn(i32) -> i64
  |x: i32| -> i64 x as i64 * 2 # ~ERROR V0602
end
```

> **For Ruby developers:** there is no `{ |x| … }` form. Use an Inline closure or a Block (`V0603`):

<!-- corpus: 06-expressions/no-brace-blocks -->
```vai
pub def doubled(xs: &[i32]) -> Vec<i32>
  xs.iter().map { |x| x * 2 }.collect() # ~ERROR V0603
end
```

**Blame span:** a Block written after a call has the call and the Block as its Blame span. Here the call returns an iterator where a `Vec` is expected, because `.collect()` is missing:

<!-- corpus: 06-expressions/trailing-block-blame -->
```vai
pub def labels(xs: &[i32]) -> Vec<String>
  xs.iter().map do |x| # ~ERROR E0308
    doubled = x * 2
    "#{x} -> #{doubled}"
  end
end
```

```rust
pub fn labels(xs: &[i32]) -> Vec<String> {
    xs.iter().map(|x| {
        let doubled = x * 2;
        format!("{x} -> {doubled}")
    })
}
```

### `move`

`move` goes before the parameters: `move |x| …` for an Inline closure, `do move |x| … end` or `do move … end` for a Block.

<!-- corpus: 06-expressions/move-closures -->
```vai
pub def adder(n: i32) -> impl Fn(i32) -> i32
  move |x| x + n
end

pub def measure(name: String) -> std.thread.JoinHandle<usize>
  std.thread.spawn do move
    println("measuring #{name}")
    name.len()
  end
end

pub def tagger(tag: String) -> impl Fn(&str) -> String
  do move |text: &str|
    upper = text.to_uppercase()
    "#{tag}: #{upper}"
  end
end
```

```rust
pub fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

pub fn measure(name: String) -> std::thread::JoinHandle<usize> {
    std::thread::spawn(move || {
        println!("measuring {name}");
        name.len()
    })
}

pub fn tagger(tag: String) -> impl Fn(&str) -> String {
    move |text: &str| {
        let upper = text.to_uppercase();
        format!("{tag}: {upper}")
    }
}
```

### Closure types

Closure types are Rust's: `impl Fn(i32) -> i32`, `Box<dyn FnMut()>`, and bounds such as `F: FnOnce() -> T`. vai has no arrow shorthand for them.

<!-- corpus: 06-expressions/closure-types -->
```vai
pub def twice(f: impl Fn(i32) -> i32, x: i32) -> i32
  f(f(x))
end

pub def run_all(tasks: Vec<Box<dyn FnMut()>>)
  for mut task in tasks
    task()
  end
end

pub def run_once(f: F) -> u32 where F: FnOnce() -> u32
  f()
end
```

```rust
pub fn twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

pub fn run_all(tasks: Vec<Box<dyn FnMut()>>) {
    for mut task in tasks {
        task();
    }
}

pub fn run_once<F>(f: F) -> u32
where
    F: FnOnce() -> u32,
{
    f()
}
```

Rust infers the lifetimes of a closure's result. `from` is only for `def` (chapter 04): when inference isn't enough, write a `def`, or use a Rust escape (chapter 10).

<!-- corpus: 06-expressions/closure-result-lifetimes -->
```vai
pub def first_words(lines: &[String]) -> Vec<&str>
  lines.iter().map(|line| line.split(' ').next().unwrap_or("")).collect()
end
```

```rust
pub fn first_words(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line.split(' ').next().unwrap_or(""))
        .collect()
}
```

### `return` in a closure

A closure follows Rust's rules: `return` leaves the closure, not the function around it.

<!-- corpus: 06-expressions/closure-return -->
```vai
pub def positives(xs: &[i32]) -> Vec<i32>
  xs.iter().filter_map do |x|
    if *x <= 0
      return None
    end
    Some(*x)
  end
  .collect()
end
```

```rust
pub fn positives(xs: &[i32]) -> Vec<i32> {
    xs.iter()
        .filter_map(|x| {
            if *x <= 0 {
                return None;
            }
            Some(*x)
        })
        .collect()
}
```

> **For Ruby developers:** a Block is a closure, not a Ruby block. `return` leaves the Block, and `break` can't leave the loop that calls it. There is no `next`: use `return` to end one call early.

<!-- corpus: 06-expressions/closure-break -->
```vai
pub def print_until_negative(xs: &[i32])
  xs.iter().for_each do |x|
    if *x < 0
      break # ~ERROR E0267
    end
    println("#{x}")
  end
end
```

```rust
pub fn print_until_negative(xs: &[i32]) {
    xs.iter().for_each(|x| {
        if *x < 0 {
            break;
        }
        println!("{x}");
    });
}
```

## Interpolated strings

An Interpolated string is an expression whose type is `String` (chapter 01). A placeholder holds any expression, including a Pipe or a closure call. Outside a Known macro that takes a format string, each such expression becomes a positional argument of `format!`.

<!-- corpus: 06-expressions/interpolation-expressions -->
```vai
pub def total(xs: &[i32]) -> i32
  xs.iter().sum()
end

pub def summary(xs: &[i32]) -> String
  largest = || xs.iter().max().copied().unwrap_or(0)
  "total #{xs |> total()}, largest #{largest()}"
end
```

```rust
pub fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

pub fn summary(xs: &[i32]) -> String {
    let largest = || xs.iter().max().copied().unwrap_or(0);
    format!("total {}, largest {}", total(xs), largest())
}
```

## vai error codes

| Code | Error |
|---|---|
| `V0601` | The right-hand side of a Pipe isn't a call with parentheses |
| `V0602` | An Inline closure declares a return type |
| `V0603` | A closure written in braces, Ruby style |
