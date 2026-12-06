# Contributing

Thanks for helping. Open an issue before a large change, so we can agree on it first.

## Build and test

```sh
cargo build
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- validate
```

CI runs the same commands on every push and pull request.

## Changes go through cister

This repository uses cister on itself. For anything beyond a typo:

1. `cargo install --path .` so the hook can find `cister`.
2. `cister new <name>` and follow `cister next` through the six stages.
3. Approve `brief.md` and `spec.md` with `cister approve` once you agree with them (or let your agent run it after you agree).
4. Run `cister verify -- cargo test`, then `cister archive`, and include the archived change in the pull request.

The design and its stated limits are in [docs/design.md](docs/design.md). If a change alters behaviour, update it and the README in the same pull request.

## Pull requests

Pull requests are squash-merged. Keep the title in the `type: summary` form used in the history (`feat:`, `fix:`, `test:`, `docs:`).
