# Advent of Code

My Advent of Code solutions, one directory per year:

- [2015](2015/)
- [2023](2023/)
- [2024](2024/)
- [2025](2025/)
- [2026](2026/)

Step-through HTML explainers for selected puzzles live in [`visuals/`](visuals/index.html) (hub for every year).

## Layout

This is a single Cargo workspace, so every year shares one `target/` build cache and one `Cargo.lock`.

- `common/` is the `advent_of_code` crate: the runner template, the `cargo solve`/`scaffold`/… CLI and shared helpers in `common/src/utils/`. Solutions use it as `advent_of_code::…`.
- `<year>/` holds that year's solutions in `src/bin/<year>-<day>.rs`, plus its `data/`.
- Shared dependency versions live in `[workspace.dependencies]` in the root `Cargo.toml`. A year opts in with `foo.workspace = true`.

## Usage

Run commands from anywhere in the repo. The year comes from, in order:

1. `--year <year>` (or `-y <year>`) on the command line,
2. the `AOC_YEAR` environment variable,
3. `AOC_YEAR=<year>` in `.env` at the repo root. Git ignores this file, so it holds your local default.
4. Otherwise, the latest year in the repo.

```sh
echo AOC_YEAR=2025 > .env
cargo scaffold 13   # creates 2025/src/bin/2025-13.rs
cargo solve 13
cargo solve 7 --year 2024
AOC_YEAR=2015 cargo all
cargo time --store -y 2024
```

## Session cookie

`cargo download`, `cargo read` and `--submit` talk to adventofcode.com directly, so no external tool is needed. They authenticate with your `session` cookie, which is read from `AOC_SESSION` in the environment or in the root `.env` file (git ignores it):

```sh
echo AOC_SESSION=<value of the session cookie from your logged-in browser> >> .env
cargo download 4
```

The cookie lasts about a month. If the site rejects it, copy a fresh one into `.env`.

To run tests, use `cargo test` for every year, `cargo test -p aoc-2024` for one year, or `cargo test -p aoc-2024 --bin 2024-07` for one day.

## Adding a year

```sh
cargo new-year 2026
```

This creates `2026/` with its `Cargo.toml`, `src/lib.rs` (for that year's own helpers), `data/` folders, `.gitignore` and a README with a benchmark table. It also adds the year to the workspace `members` and to the list above. 2026 then becomes the default year, unless your `.env` sets another. Run `cargo scaffold 1` to start.
