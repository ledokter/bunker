<p align="center">
  <img alt="BUNKER" src="docs/readme/bunker-banner.png" width="360">
</p>

# Contributing to BUNKER

Thanks for wanting to help!

## Where to start

- **Bugs and requests:** [open an issue](https://github.com/ledokter/bunker/issues/new/choose).
- **Security problems:** never in public: see [SECURITY.md](SECURITY.md).
- **A bug that is also in rustyfiles** (the program BUNKER comes from) is best reported to
  [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles/issues) too.

## Building

You need [Rust](https://rustup.rs) (stable) and the Visual Studio Build Tools with the
"Desktop development with C++" workload.

```
cargo run --release -p rf-app --bin bunker      # run it
cargo test -p rf-app -p rf-win -p rf-core       # the main test suites
```

Try your change in a copy that does not touch your own settings:

```
$env:BUNKER_CONFIG_DIR = "$env:TEMP\bunker-test"; $env:BUNKER_MULTI_INSTANCE = "1"
cargo run -p rf-app --bin bunker -- C:\some\folder
```

## Pull requests

Working with an AI coding tool? Point it at [AGENTS.md](AGENTS.md) first: the same rules, written for it.

- **One change per pull request**, small and focused.
- **Say what was wrong and how you tried the fix**, with a picture for anything visible.
- **New settings are off by default** unless the change fixes something, and each has a switch of its
  own in Settings.
- **Commit titles:** short and plain English, under 72 characters.
- **Code comments** explain *why*, in plain English. The project does not run `rustfmt` on the whole
  tree: please don't reformat files you didn't change.
- **Tests:** add one for logic that can break (parsing, sorting, file operations). The suites must
  pass.
- **No emoji in the interface:** icons come from [Lucide](https://lucide.dev) or
  [Tabler](https://tabler.io/icons).

## Texts in the interface

The interface is written in English and shown in 48 languages. A new text goes through `t!("...")`
with its English wording and is added to the list in `crates/rf-app/src/i18n_en.rs`; then
`python scripts/i18n_source.py` brings `crates/rf-app/locales/_source.json` up to date. Corrections
to a translation are welcome: each language is one JSON file in `crates/rf-app/locales/`.

## License

BUNKER is MIT licensed. By sending a pull request you agree that your contribution is released
under the same license.
