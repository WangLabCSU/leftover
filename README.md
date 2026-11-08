# leftover

[<img alt="github" src="https://img.shields.io/badge/github-WangLabCSU/leftover-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20">](https://github.com/WangLabCSU/leftover)
[<img alt="crates.io" src="https://img.shields.io/crates/v/leftover.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/leftover)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-leftover-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">](https://docs.rs/leftover)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/WangLabCSU/leftover/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/WangLabCSU/leftover/actions?query=branch%3Amain)

`leftover` is a `BufRead` adapter for data that spans buffer boundaries.
It lets your parser keep a partial record and finish it with bytes from later
reads.

```rust
use std::io::BufReader;

use leftover::LeftoverReader;

let input = BufReader::with_capacity(3, b"abcdef".as_slice());
let mut reader = LeftoverReader::new(input);

reader.fill_view().unwrap().accumulate(); // Save "abc".
let view = reader.fill_view().unwrap();
assert_eq!(view.leftover(), b"abc");
assert_eq!(view.buffer(), b"def");
assert_eq!(view.take_view(2), b"abcde");
```

`take_view(2)` takes all saved bytes plus the first two bytes of the current
chunk. `take_owned(2)` copies the same data into a `Vec<u8>`.
