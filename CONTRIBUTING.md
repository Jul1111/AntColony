# Contributing

Bug reports, sources about ants and code are all welcome.

## Before you write code

Open an issue first for anything larger than a fix, so that we agree on the idea.

## Rules of the code

- **`forage_core` has no graphics** and gives the same run for the same seed. Other systems round
  sines differently, so their run differs: a test must not depend on one lucky seed.
- **`forage_viz` is made of independent plugins** that only share resources and messages.
- **No hardcoded values:** parameters, sizes, colors and keys are in
  [`config/default.toml`](config/default.toml).
- **Behaviour has a source.** A number comes from an article on *Lasius niger* if there is one.
  Otherwise its comment says that it is an assumption, or which species it was measured on.
- **Choices are written down** in [`docs/decisions.md`](docs/decisions.md), with their limits and
  the alternatives.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

If ants behave differently, also replay the experiments, and compare with
[`docs/validation.md`](docs/validation.md):

```sh
cargo run --release -p forage_bench
```

One pull request does one thing. By contributing, you agree that your work is under the
[MIT license](LICENSE).
