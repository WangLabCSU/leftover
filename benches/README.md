# Reader benchmark

Compare ways to read newline-delimited records with `LeftoverReader` and
`BufReader`, including `leftover::read_until` and `BufRead::read_until`.

The benchmark requires Rust 1.70 or newer. Run from the project root and put
benchmark options after `--`:

```text
cargo bench --bench reader -- [MiB] [rounds] [passes] [options]
```

| Argument                 | Default    | Meaning                                                                |
| ------------------------ | ---------- | ---------------------------------------------------------------------- |
| `MiB`                    | `4`        | Minimum input size in MiB per workload.                                |
| `rounds`                 | `9`        | Measured rounds; two warmup rounds run first.                          |
| `passes`                 | `4`        | Complete reads of the input per round.                                 |
| `--summary=yes`          | Default    | Mix sizes into workloads.                                              |
| `--summary=no`           | —          | Measure each selected size separately; requires `--size` or `--range`. |
| `--size BYTES`           | —          | Select a payload size; may be repeated.                                |
| `--range START:END:STEP` | —          | Select payload sizes from start to end with the given step, in bytes.  |
| `--all-sizes`            | —          | Select 10 B, 20–1500 B in steps of 20 B, and 4/8/16/32/64/100 KiB.     |
| `--test`                 | —          | Verify output bytes without timing.                                    |
| `--help`, `-h`           | —          | Print usage.                                                           |

Supply `MiB`, `rounds`, and `passes` in that order, using positive integers.
You can repeat or combine `--size` and `--range`; a range includes its end
when the step reaches it. Use `--all-sizes` with `--summary=yes`, without
`--size` or `--range`.

The nine methods take turns running first over the default nine rounds.

```sh
# Four mixed-size workloads, using 4 MiB, 9 measured rounds, and 4 passes per round.
cargo bench --bench reader

# Measure selected payload sizes separately.
cargo bench --bench reader -- --summary=no --size 100 --size 500

# Measure 10, 20, 40, ..., 500 B separately.
cargo bench --bench reader -- --summary=no --size 10 --range 20:500:20

# Faster run: 1 MiB, 3 rounds, and 1 pass per round.
cargo bench --bench reader -- 1 3 1 --summary=no --size 100

# Verify all output bytes without timing.
cargo bench --bench reader -- 1 --test --summary=no --size 100
```

Sizes exclude the final newline byte. By default, the benchmark runs four
groups: 10 and 20–500 B, 520–1000 B, 1020–1500 B (20 B steps), and 4, 8,
16, 32, 64, 100 KiB. Each group mixes its sizes and contains at least the
requested MiB and 64 records.

Use `--summary=no` to measure each selected size separately. With
`--summary=yes`, your selected sizes are mixed into a single group.

## Reading the results

Each size group runs on both an in-memory `Cursor` and a cached file, with
results in separate tables. All input buffers are fixed at 8 KiB. Records
that span reads are collected in a growable `Vec`. File results reflect
cached reads rather than disk speed.

- **Median, min, max ns:** nanoseconds per record, calculated from full-pass
  averages. Lower is faster.
- **MiB/s:** throughput calculated from the median. Higher is faster.
- **Output groups:** methods return a borrowed `&[u8]`, allocate a new
  `Vec<u8>` per record, or reuse a `Vec<u8>`. Compare methods within the same
  group. Even borrowed results need copying when a record spans reads.
- **Green median:** fastest in its output group; ties are also highlighted.
  Color is disabled when output is redirected or `NO_COLOR` is set.

The timer covers reader setup, reading, newline search, record handling,
a sampled checksum, and cleanup. Every record is checked before timing.
Generating input and rewinding the file are excluded.
