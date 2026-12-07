# 08. Error handling

This chapter covers Tail values, `?`, Unit-result functions and the Optional shorthand `T?`. Each example is a Corpus case: vai source, then its Generated Rust. A case with only vai source fails in Lowering. If an example and its file in `spec/corpus/` disagree, the file wins.

vai has no semicolons, so Lowering decides which line is a function's value from its signature, never from the line's type (ADR 0006).

## Tail values

In a function with a declared return type, the last expression is the Tail value. It lowers without `;`. In a function with no declared return type, the last line is a statement and lowers with `;`. `return` is Rust's.

<!-- corpus: 08-error-handling/tail-values -->
```vai
pub def area(width: u32, height: u32) -> u32
  width * height
end

pub def log_area(width: u32, height: u32)
  println("#{width * height}")
end

pub def first_or_zero(xs: &[i32]) -> i32
  if xs.empty?()
    return 0
  end
  xs[0]
end
```

```rust
pub fn area(width: u32, height: u32) -> u32 {
    width * height
}

pub fn log_area(width: u32, height: u32) {
    println!("{}", width * height);
}

pub fn first_or_zero(xs: &[i32]) -> i32 {
    if xs.is_empty() {
        return 0;
    }
    xs[0]
}
```

Without a return type, the last line's value is dropped:

<!-- corpus: 08-error-handling/missing-return-type -->
```vai
pub def area(width: u32, height: u32)
  width * height # ~WARN unused_must_use
end
```

```rust
pub fn area(width: u32, height: u32) {
    width * height;
}
```

A closure's last expression is always its Tail value, with or without a return type:

<!-- corpus: 08-error-handling/closure-tails -->
```vai
pub def doubled(xs: &[i32]) -> Vec<i32>
  xs.iter().map do |x|
    println("doubling #{x}")
    x * 2
  end
  .collect()
end
```

```rust
pub fn doubled(xs: &[i32]) -> Vec<i32> {
    xs.iter()
        .map(|x| {
            println!("doubling {x}");
            x * 2
        })
        .collect()
}
```

## `?`

`?` is Rust's, on both `Result` and `Option`. A `?` that ends a name and is followed by `(` is part of a Predicate name instead, as in `.empty?()` (chapter 01).

<!-- corpus: 08-error-handling/question-mark -->
```vai
pub def parse_pair(text: &str) -> Result<(i32, i32), std.num.ParseIntError>
  left, right = text.split_once(',').unwrap_or((text, "0"))
  Ok((left.trim().parse()?, right.trim().parse()?))
end

pub def first_line_empty(text: &str) -> Option<bool>
  Some(text.lines().next()?.trim().empty?())
end
```

```rust
pub fn parse_pair(text: &str) -> Result<(i32, i32), std::num::ParseIntError> {
    let (left, right) = text.split_once(',').unwrap_or((text, "0"));
    Ok((left.trim().parse()?, right.trim().parse()?))
}

pub fn first_line_empty(text: &str) -> Option<bool> {
    Some(text.lines().next()?.trim().is_empty())
}
```

## Unit-result functions

A function is a Unit-result function when the last path segment of its declared return type is `Result` and the first generic argument is `()`: `Result<(), E>`, `io.Result<()>`.

- Every line of its body lowers as a statement, as in a function with no return type.
- `Ok(())` is appended, unless the last line is a `return`.
- A bare `return` lowers to `return Ok(())`.

<!-- corpus: 08-error-handling/unit-result -->
```vai
use std.io.Write

pub def save(out: &mut Vec<u8>, lines: &[&str]) -> std.io.Result<()>
  for line in lines
    if line.empty?()
      return
    end
    out.write_all(line.as_bytes())?
  end
  out.flush()?
end

pub def check(n: i32) -> Result<(), String>
  if n < 0
    return Err("negative".to_string())
  end
  println("#{n}")
end

pub def finish(out: &mut Vec<u8>) -> std.io.Result<()>
  out.write_all(b"done")?
  return out.flush()
end
```

```rust
use std::io::Write;

pub fn save(out: &mut Vec<u8>, lines: &[&str]) -> std::io::Result<()> {
    for line in lines {
        if line.is_empty() {
            return Ok(());
        }
        out.write_all(line.as_bytes())?;
    }
    out.flush()?;
    Ok(())
}

pub fn check(n: i32) -> Result<(), String> {
    if n < 0 {
        return Err("negative".to_string());
    }
    println!("{n}");
    Ok(())
}

pub fn finish(out: &mut Vec<u8>) -> std::io::Result<()> {
    out.write_all(b"done")?;
    return out.flush();
}
```

A Unit-result function can't use a `Result` as its Tail value. To pass one on, write `return f.flush()` or `f.flush()?`. A last line that is a `Result` with no `?` drops its error. rustc warns about this (`unused_must_use`), and vai reports the warning as an error:

<!-- corpus: 08-error-handling/unit-result-dropped-error -->
```vai
use std.io.Write

pub def save(out: &mut Vec<u8>) -> std.io.Result<()>
  out.write_all(b"data")?
  out.flush() # ~ERROR unused_must_use
end
```

```rust
use std::io::Write;

pub fn save(out: &mut Vec<u8>) -> std::io::Result<()> {
    out.write_all(b"data")?;
    out.flush();
    Ok(())
}
```

The rule reads only the spelling of the return type. A type alias that hides the `()`, such as `type Res = Result<(), E>`, doesn't make a Unit-result function, and a local type named `Result` does.

**Blame span:** the return type, for the appended `Ok(())` and for a bare `return`. Here `Result` is a local enum, so `Ok(())` has the wrong type:

<!-- corpus: 08-error-handling/unit-result-blame -->
```vai
pub enum Result<T>
  Done(T)
end

pub def run() -> Result<()> # ~ERROR E0308
  println("running")
end
```

```rust
pub enum Result<T> {
    Done(T),
}

pub fn run() -> Result<()> {
    println!("running");
    Ok(())
}
```

## Optional shorthand

In a type, `T?` means `Option<T>`. The `?` wraps everything to its left, up to the enclosing `<`, `(` or `,`:

| vai | Generated Rust |
|---|---|
| `&User?` | `Option<&User>` |
| `&(User?)` | `&Option<User>` |
| `Vec<String>?` | `Option<Vec<String>>` |
| `Vec<&String?>` | `Vec<Option<&String>>` |
| `i32??` | `Option<Option<i32>>` |

`Option<T>` stays valid. There is no shorthand for `Result`.

<!-- corpus: 08-error-handling/optional-shorthand -->
```vai
pub struct User
  pub id: u32
  pub name: String
  pub nickname: String?
end

pub def find(users: &[User], id: u32) -> &User?
  users.iter().find(|u| u.id == id)
end

pub def cached?(cache: &(User?)) -> bool
  cache.some?()
end

pub def names(users: &[User]) -> Vec<String>?
  if users.empty?()
    None
  else
    Some(users.iter().map(|u| u.name.clone()).collect())
  end
end

pub def nicknames(users: &[User]) -> Vec<&String?>
  users.iter().map(|u| u.nickname.as_ref()).collect()
end

pub def parsed(text: &str) -> i32??
  Some(text.parse().ok())
end

pub def same(value: Option<i32>) -> i32?
  value
end
```

```rust
pub struct User {
    pub id: u32,
    pub name: String,
    pub nickname: Option<String>,
}

pub fn find(users: &[User], id: u32) -> Option<&User> {
    users.iter().find(|u| u.id == id)
}

pub fn is_cached(cache: &Option<User>) -> bool {
    cache.is_some()
}

pub fn names(users: &[User]) -> Option<Vec<String>> {
    if users.is_empty() {
        None
    } else {
        Some(users.iter().map(|u| u.name.clone()).collect())
    }
}

pub fn nicknames(users: &[User]) -> Vec<Option<&String>> {
    users.iter().map(|u| u.nickname.as_ref()).collect()
}

pub fn parsed(text: &str) -> Option<Option<i32>> {
    Some(text.parse().ok())
}

pub fn same(value: Option<i32>) -> Option<i32> {
    value
}
```

**Blame span:** the type, including its `?`. Here `str` has no size, so it can't be held in an `Option`:

<!-- corpus: 08-error-handling/optional-shorthand-blame -->
```vai
pub struct Label
  pub text: str? # ~ERROR E0277
end
```

```rust
pub struct Label {
    pub text: Option<str>,
}
```

Open: what `?` wraps in function types and bounds (`fn(i32) -> i32?`, `impl Fn() -> i32?`), `T?` together with `from`, whether vai warns about `T??`, Blocks whose return type is a Unit-result type, and how a type alias is written ([#71](https://github.com/marcelocg/vai/issues/71)).

## Rejected alternatives

vai keeps Rust's `Result`, `Option`, `?`, `.unwrap()` and `.expect()`. It doesn't wrap a Tail value in `Ok` for you: only a Unit-result function gets an `Ok`, and only `Ok(())`.

<!-- corpus: 08-error-handling/no-implicit-ok -->
```vai
pub def answer() -> Result<i32, String>
  42 # ~ERROR E0308
end
```

```rust
pub fn answer() -> Result<i32, String> {
    42
}
```

> **For Ruby developers:** there is no `rescue`, and no raising `parse!()` beside `parse()`. A name can't end in `!` (`V0104`, chapter 01). Panics stay visible as `.unwrap()` and `.expect()`.

> **For Elixir developers:** there are no `{:ok, x}` tuples (`V0105`, chapter 01) and no `with`. Match on `Ok(x)`, `Err(e)`, `Some(x)` and `None`, use `?`, or use let-else (chapter 07).
