# mise Cold Start Reproduction

Minimal reproduction for a mise cold start performance issue related to `indicatif::MultiProgress` initialization.

## Issue

On Windows, creating a `MultiProgress` instance can cause noticeable startup delays. This reproduction isolates the relevant code path to measure the impact.

## Usage

```bash
# Without verbose (creates MultiProgress)
cargo run --release

# With verbose (skips MultiProgress)
cargo run --release -- -v
```

## What it measures

1. `console::user_attended_stderr()` - checks if stderr is a TTY
2. `console::user_attended()` - checks if stdout is a TTY
3. `MultiProgress::new()` creation time
4. Adding a `ProgressBar` to the MultiProgress

The difference in total time between verbose and non-verbose modes shows the overhead introduced by MultiProgress initialization.
