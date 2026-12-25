# AntColony — working rules

## Workflow
- Every design or implementation step is validated by the owner **before** code is written.
- `main` only receives merged pull requests. One feature = one `feat/<name>` branch = one PR.
- Claude opens PRs; the owner reviews and merges. Claude never merges.
- Every accepted architectural choice is appended to `docs/decisions.md` (in the PR that implements it).
- Before opening a PR: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

## Architecture
- `aco_core` stays free of Bevy / GUI dependencies; it is deterministic given a seed.
- ACO variants implement the `AcoVariant` trait (`choose_next`, `local_update`, `global_update`)
  and are selected from config via a tagged enum (`kind = "acs" | "max_min"`).
- Simulation advances step by step (`step()` = every ant moves one node) and per iteration (`iterate()`).

## Configuration
- No hardcoded values: parameters, instance generation, rendering sizes, theme colors and window
  settings come from TOML (`config/default.toml`, overridable with `--config <path>`).
