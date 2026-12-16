# Nost

Nost is a markdown-based note generator that adheres to the NOT format.

Whenever you need to take notes, Nost helps you create files following the structure: year/month/week number/day number/default-file-not.

For example, if you add a note on the 6th of June 2025:

```txt
2025/
  06/
    1/
      06/
        06/default.md
```

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (includes `cargo`)

## Build the app

```sh
cargo build --release
```

Optional: add an alias

```sh
alias nost="RUST_LOG=warn /path/to/nost/target/release/nost"
```

## Configure the app

Copy `config.toml.dist` into `~/.config/nost/config.toml`
(or `$XDG_CONFIG_HOME/nost/config.toml` if `XDG_CONFIG_HOME` is set) and update the values:

```sh
mkdir -p ~/.config/nost && cp config.toml.dist ~/.config/nost/config.toml
```

For example:

```toml
not_path="/path/to/your/notes"
language="fr"
```

Optional keys: `work_day_last_hour`, and `work_daily_rate` / `work_currency`
for the salary shown by `nost stats`. See `config.toml.dist`.

To use another file, pass `--config <FILE>` before the command (e.g. `nost --config ./config.toml n`).

A `config.toml` at the root of the nost checkout is still read when the default file
does not exist, with a deprecation warning: move it to `~/.config/nost/config.toml`.

Logs are set with the `RUST_LOG` environment variable (e.g. `RUST_LOG=debug`).

## Create a note

```sh
cargo run new
```

Or

```sh
cargo run n
```

### Create a note for a specific date (WIP)

By default a note is created for today. You can also pass an optional date
argument in `YYYY-MM-DD` format to create (or open) the note for that day:

```sh
cargo run new 2026-07-31
```

Or with the short alias:

```sh
cargo run n 2026-07-31
```

The date must be strictly formatted as `YYYY-MM-DD` (zero-padded month and day).
An invalid or malformed date exits with an error.

## Work sessions (WIP)

Begin a work session:

```sh
cargo run work
```

Or

```sh
cargo run w
```

End a work session:

```sh
cargo run work
```

Or

```sh
cargo run w
```

Display work stats:

```sh
cargo run stats
```

Or

```sh
cargo run s
```

### Half days

A worked day counts as one day in the stats (and the salary). To count a day
as a half day:

```sh
cargo run work-day 2026-12-11 --half
```

Or `cargo run wd 2026-12-11 --half`. Use `--full` to count it back as a full day.
Half days are stored in `.nost/days/<YYYY-MM>.ndjson`.

## Commit the day's notes

Commit, in the notes repo (`not_path`), the notes of the day and nost's work dates (`.nost/`).
Changes to the notes since the previous work day are committed too, and listed.
Any other change is left out and listed as a warning.

```sh
cargo run commit
```

Or, for a given day:

```sh
cargo run c 2026-12-16
```

The message is `Add 16th of december` for a new day, `Complete 16th of december` once the day was committed.

## Work day recap (WIP)

Write the `## Bilan` section of the day's work note with [Claude Code](https://claude.com/claude-code):
what was done today and the plan for the next work day, without naming people.

Requires the `claude` CLI (set `claude_path` in the configuration if it is not in your `PATH`).

```sh
cargo run work-day-recap
```

Or, for a given day:

```sh
cargo run d 2026-07-31
```

Running it again replaces the existing `## Bilan` section.

## Write the month's work summary

`nost work-month-recap` (alias `m`) sends the work notes (`*.work.md`) of the month to Claude
and writes the summary in `<not_path>/<year>/<month>/monthly-summary.work.md`.
The work month runs from the 25th of the previous month to the 24th of the month;
days without a work note are skipped.

```sh
cargo run work-month-recap
```

Or, for a given month:

```sh
cargo run m 2026-11
```

Running it again replaces the file.

## Development

Unit tests:

```sh
cargo test
```

Style:

```sh
cargo clippy --verbose -- -D warnings
```

Linter:

```sh
cargo fmt -- --check
```
