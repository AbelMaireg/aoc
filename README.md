# Advent of Code

My Advent of Code solutions, one directory per year:

- [2015](2015/)
- [2024](2024/)
- [2025](2025/)

## Layout

This is a single Cargo workspace, so every year shares one `target/` build cache and one `Cargo.lock`.

- `common/` is the `advent_of_code` crate: the runner template, the `cargo solve`/`scaffold`/… CLI and shared helpers in `common/src/utils/`. Solutions use it as `advent_of_code::…`.
- `<year>/` holds that year's solutions in `src/bin/<year>-<day>.rs`, plus its `data/`. Its `.cargo/config.toml` sets `AOC_YEAR`.
- Shared dependency versions live in `[workspace.dependencies]` in the root `Cargo.toml`. A year opts in with `foo.workspace = true`.

## Usage

Run the usual commands from inside a year directory:

```sh
cd 2025
cargo scaffold 13   # creates src/bin/2025-13.rs
cargo solve 13
cargo all
cargo time --store
```

To run every year's tests at once, use `cargo test --workspace` from the root.

## Adding a year

1. Copy an existing year's `Cargo.toml` and `.cargo/config.toml` into a new `<year>/` directory, then change the package name and `AOC_YEAR`.
2. Add the directory to `members` in the root `Cargo.toml`.
3. Create `data/{inputs,examples,puzzles}/` and run `cargo scaffold 1` from inside it.
