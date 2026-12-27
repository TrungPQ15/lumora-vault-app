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

## Branch flow

| Branch        | Holds                         | Receives pull requests from         |
| ------------- | ----------------------------- | ----------------------------------- |
| `develop`     | the next changes (default)    | work branches, and `main` merged back |
| `staging`     | the release candidate         | `develop` only                      |
| `main`        | released versions             | `staging` only                      |

1. Branch from `develop`: `feature/<topic>`, `fix/<topic>`, `docs/<topic>`,
   `chore/<topic>`.
2. Open a pull request into `develop`. Squash-merge it once the checks pass.
3. To release, open a pull request from `develop` into `staging`, install the
   release candidate built by `staging-cd` on each system, then open one from `staging` into
   `main`. Use merge commits for these two, so the branches share history.
4. A new version stays a draft until the installers for every system are attached.
   If one fails, rerun the failed jobs of `main-release`; the last job publishes it.
5. After a release, merge `main` back into `develop` if they differ.

The `branch-flow` check fails a pull request that skips a step.

## Pull requests

- Keep each pull request to one change. Add a screenshot for interface changes.
- Write commit messages as [Conventional Commits](https://www.conventionalcommits.org):
  `feat: …`, `fix: …`, `docs: …`, `refactor: …`, `test: …`, `ci: …`, `chore: …`.
  Releases and installers are created from them automatically.
- Code, comments and documentation are written in English.
- Read [docs/coding-rules.md](docs/coding-rules.md) and
  [docs/extending.md](docs/extending.md).

## Branch rules

[`.github/rulesets`](.github/rulesets) holds one ruleset per long-lived branch.
A maintainer imports each file once under **Settings → Rules → Rulesets → New
ruleset → Import a ruleset**. Each one:

- blocks deleting the branch and force pushes;
- requires a pull request, with every review conversation resolved;
- requires the checks `Branch flow`, `checks / Build` and `checks / Tests`.

`develop` accepts squash and merge commits; `staging` and `main` accept merge
commits only.

## Interface rules

- Every visible text goes through `i18n`; add the key to all five files in
  `ui/locales` (`en`, `vi`, `zh`, `ja`, `ko`). The tests fail otherwise.
- Use the design tokens in `ui/styles.css` instead of new colours.
- Controls need a visible label or an `aria-label`, and must work with the
  keyboard.
- Engine behaviour belongs in
  [lumora-vault](https://github.com/TrungPQ15/lumora-vault); this repository
  only presents it.
