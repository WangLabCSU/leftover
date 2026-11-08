//! A [`BufRead`] adapter for processing data across buffer boundaries.
//!
//! [`LeftoverReader`] lets your parser save a partial record and continue working
//! with it as more input arrives. Each view exposes the saved prefix alongside
//! the current input chunk.
//!
//! # Example
//!
//! Read newline-delimited records into separate vectors, including a final record
//! without a newline. The four-byte buffer makes both records span reads.
//!
//! ```rust
//! use std::io::{self, BufReader};
//!
//! use leftover::LeftoverReader;
//!
//! let input = BufReader::with_capacity(4, b"hello\nworld".as_slice());
//! let mut reader = LeftoverReader::new(input);
//! let mut records = Vec::new();
//!
//! loop {
//!     let view = reader.fill_view()?;
//!     if view.buffer().is_empty() {
//!         if !view.leftover().is_empty() {
//!             records.push(view.take_owned(0));
//!         }
//!         break;
//!     }
//!
//!     match view.buffer().iter().position(|&byte| byte == b'\n') {
//!         Some(index) => records.push(view.take_owned(index + 1)),
//!         None => view.accumulate(),
//!     }
//! }
//!
//! assert_eq!(records, [b"hello\n".to_vec(), b"world".to_vec()]);
//! # Ok::<(), io::Error>(())
//! ```
//!
//! # Using a view
//!
//! [`fill_view()`](LeftoverReader::fill_view) borrows the
//! [`leftover()`](LeftoverView::leftover) and [`buffer()`](LeftoverView::buffer)
//! separately. It can read more input; the view's methods do not read from the
//! source. If you need more data, [`accumulate()`](LeftoverView::accumulate) copies
//! the current chunk into the leftover, allocating more space if needed.
//!
//! Once you know where a record ends, take or discard it. The `end` argument
//! counts bytes from the current chunk; all of the leftover is included. With
//! leftover `ab` and chunk `cdef`, `end = 2` selects `abcd`. Use `end = 0` to take
//! or discard just the leftover.
//!
//! - [`take_view(end)`](LeftoverView::take_view) borrows the chunk directly when
//!   there is no leftover. Otherwise it copies the selected chunk bytes into the
//!   leftover and borrows the combined data, allocating more space if needed.
//! - [`take_owned(end)`](LeftoverView::take_owned) copies the result into a new
//!   vector. A nonempty result gets its own allocation.
//! - [`consume(end)`](LeftoverView::consume) discards the selected data without
//!   copying it.
//!
//! These operations consume the view. Finish using a borrowed result before
//! filling the next view; use `take_owned` to keep a record beyond the next read.
//!
//! To inspect data without consuming it, [`slice(range)`](LeftoverView::slice)
//! returns two borrowed slices without copying, and [`get(index)`](LeftoverView::get)
//! returns one byte. Both count from the start of the leftover. In the example
//! above, `slice(1..4)` borrows `b` and `cd`. Ranges can be open-ended or inclusive,
//! such as `..`, `2..`, or `..=3`; invalid ranges and indices panic.
//!
//! [`LeftoverReader`] uses this view API rather than implementing
//! [`Read`](std::io::Read) or [`BufRead`](std::io::BufRead). The crate also provides
//! [`read_until`] for appending through a delimiter into a reusable vector.

mod read_until;
mod reader;

pub use self::read_until::read_until;
pub use self::reader::{LeftoverReader, LeftoverView};
