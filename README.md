# Advent of Code 2025

Rust solutions for days 1 and 2, plus day 3 part 1.

## Run a solution

Pass the day, part, and path to your own puzzle input:

```bash
cargo run -- 1 1 path/to/day1-input.txt
cargo run -- 1 2 path/to/day1-input.txt
cargo run -- 2 1 path/to/day2-input.txt
cargo run -- 2 2 path/to/day2-input.txt
cargo run -- 3 1 path/to/day3-input.txt
```

The program prints the answer. It reports invalid input or unsupported parts on stderr and exits with an error.

Run the unit tests with `cargo test`.

## Structure and progress

- `src/main.rs` selects a solver and reads the requested input file.
- `src/dayN.rs` contains each day's solution and unit tests.
- Day 1: parts 1 and 2.
- Day 2: parts 1 and 2.
- Day 3: part 1. Part 2 is not implemented.

## Licence

MIT
