# Contributing to UtahClaw

Thank you for improving UtahClaw. This project values **small, reviewable changes** and **documentation that matches behavior**.

## Before you code

1. Read [Technical architecture](technical/architecture.md) so claims in docs stay honest.
2. If you change user-visible behavior, update:
   - [README](../README.md) quick start or tables, and/or
   - the relevant guide under [docs/guides/](guides/).

## Development commands

```bash
cargo fmt
cargo clippy
cargo test
cargo build --release
```

## Pull request checklist

- Describe **what** changed and **why** in plain language.
- Note any **breaking** changes to `.utah` format or CLI arguments.
- If you add dependencies, justify size and maintenance cost.

## Code style

- Match existing naming and error handling (`thiserror` for library errors).
- Avoid drive-by refactors unrelated to the issue.

## Questions

Open a discussion or issue with a short repro for bugs (OS, Rust version, command output).
