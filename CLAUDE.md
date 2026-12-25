# AntColony — working rules

## Workflow
- Every design or implementation step is validated by the owner **before** code is written.
- `main` only receives merged pull requests. One feature = one `feat/<name>` branch = one PR.
- Claude opens PRs; the owner reviews and merges. Claude never merges.
- Every accepted architectural choice is appended to `docs/decisions.md` (in the PR that implements it).
- Before opening a PR: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

## Architecture
- `forage_core` stays free of Bevy / GUI dependencies; it is deterministic given a seed.
- `forage_viz` is a set of independent Bevy plugins that share data only through resources
  and messages.
- The foraging model is described in `docs/decisions.md` (D-21).

## Configuration
- No hardcoded values: simulation parameters, world, rendering sizes, theme colors and window
  settings come from TOML (`config/default.toml`, overridable with `--config <path>`).
