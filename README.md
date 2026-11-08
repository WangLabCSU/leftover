# leftover

[<img alt="github" src="https://img.shields.io/badge/github-WangLabCSU/leftover-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20">](https://github.com/WangLabCSU/leftover)
[<img alt="crates.io" src="https://img.shields.io/crates/v/leftover.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/leftover)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-leftover-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">](https://docs.rs/leftover)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/WangLabCSU/leftover/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/WangLabCSU/leftover/actions?query=branch%3Amain)

`leftover` is a [`BufRead`](https://doc.rust-lang.org/std/io/trait.BufRead.html)
adapter for parsing records that span buffer boundaries. It keeps a partial
record available alongside the next input chunk. Your parser decides where a
record ends; `LeftoverReader` carries its bytes between reads.

[API documentation](https://docs.rs/leftover) ·
[Benchmark guide](https://github.com/WangLabCSU/leftover/blob/main/benches/README.md)

## Usage

Requires Rust 1.95 or newer.

```toml
[dependencies]
leftover = "0.0.2"
```

Here, a newline marks the end of a record. The small buffer forces records to
span reads; the final record has no newline. Each completed record is copied
into its own `Vec<u8>` so it can be kept after reading the next one.

```rust
use std::io::{self, BufReader};

use leftover::LeftoverReader;

fn main() -> io::Result<()> {
    let input = BufReader::with_capacity(4, b"hello\nworld".as_slice());
    let mut reader = LeftoverReader::new(input);
    let mut records = Vec::new();

    loop {
        let view = reader.fill_view()?;
        if view.buffer().is_empty() {
            if !view.leftover().is_empty() {
                records.push(view.take_owned(0));
            }
            break;
        }

        match view.buffer().iter().position(|&byte| byte == b'\n') {
            Some(index) => records.push(view.take_owned(index + 1)),
            None => view.accumulate(),
        }
    }

    assert_eq!(records, [b"hello\n".to_vec(), b"world".to_vec()]);
    Ok(())
}
```

For a file, wrap `File::open(path)?` in `BufReader::new(...)` and pass it to
`LeftoverReader::new(...)` in the same way. This loop searches only the current
chunk; bytes already saved by `accumulate()` do not need to be scanned again.

## Working with a view

`fill_view()` borrows two parts: `leftover()` contains bytes saved from earlier
chunks, and `buffer()` contains the current chunk. Filling a view can read more
input, but does not join or copy these two parts.

| Operation         | Behavior and copying                                                                                |
| ----------------- | --------------------------------------------------------------------------------------------------- |
| `accumulate()`    | Copy the current chunk to the end of the leftover, allocating more space if needed.                 |
| `slice(range)`    | Borrow a range across both parts as two slices, without copying.                                    |
| `get(index)`      | Return one byte, counting from the start of the leftover.                                           |
| `take_view(end)`  | Return one borrowed slice. With leftover, copy the selected chunk bytes into it; this may allocate. |
| `take_owned(end)` | Copy the result into a new vector; a nonempty result gets its own allocation.                       |
| `consume(end)`    | Discard the leftover and the selected chunk bytes without copying.                                  |

`take_view`, `take_owned`, and `consume` use **all of the leftover plus the first
`end` bytes of the current chunk**. For leftover `ab` and chunk `cdef`,
`take_view(2)` returns `abcd`. Use `end = 0` to take or discard just the leftover.
With no leftover, `take_view` borrows directly from the chunk without copying.

`slice` and `get` instead count from the start of the combined data. In the same
example, `slice(1..4)` borrows `b` and `cd`. `slice` also accepts ranges such as
`..`, `2..`, and `..=3`. Invalid ranges or indices panic.

Taking, consuming, or accumulating uses up the view. Finish using a borrowed
result before filling the next view; use `take_owned` when the result needs to
outlive that next read.

`LeftoverReader` has its own view API and does not implement `Read` or `BufRead`.
For reading through a delimiter into a reusable vector, the crate also provides
[`read_until`](https://docs.rs/leftover/latest/leftover/fn.read_until.html).
