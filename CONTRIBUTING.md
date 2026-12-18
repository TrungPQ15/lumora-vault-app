# Contributing

Thank you for helping improve Lumora Vault.

## Development

You need Rust 1.100 or newer, the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system,
and:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cargo tauri dev
```

Ollama is needed to try answers and workflows for real; the tests do not need
it. The first build compiles LanceDB and takes several minutes.

Before opening a pull request, run:

```sh
cargo fmt --all
cargo clippy -p lumora-vault-ui --target wasm32-unknown-unknown -- -D warnings
(cd ui && trunk build)
cargo clippy -p lumora-vault-app --all-targets -- -D warnings
cargo test --workspace
```

## Pull requests

- Keep each pull request to one change. Add a screenshot for interface changes.
- Write commit messages as [Conventional Commits](https://www.conventionalcommits.org):
  `feat: …`, `fix: …`, `docs: …`, `refactor: …`, `test: …`, `ci: …`, `chore: …`.
  Releases and installers are created from them automatically.
- Code, comments and documentation are written in English.

## Interface rules

- Every visible text goes through `i18n`; add the key to all five files in
  `ui/locales` (`en`, `vi`, `zh`, `ja`, `ko`). The tests fail otherwise.
- Use the design tokens in `ui/styles.css` instead of new colours.
- Controls need a visible label or an `aria-label`, and must work with the
  keyboard.
- Engine behaviour belongs in
  [lumora-vault](https://github.com/TrungPQ15/lumora-vault); this repository
  only presents it.
