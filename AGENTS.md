# Lumora Vault app: agent guidance

Read [`docs/coding-rules.md`](docs/coding-rules.md) before changing code. When
this repository is opened inside the parent Lumora workspace, also follow
`../WORKSPACE_RULES.md`.

- Rust workspace: `ui` (Leptos 0.8 CSR, compiled to WebAssembly by Trunk) and
  `src-tauri` (Tauri 2 shell). The engine is `vault-core` from the
  `lumora-vault` repository, by git tag; change engine behaviour there.
- Everything runs locally. Never add calls to cloud services or analytics, and
  keep the content security policy closed to the network.
- All visible text goes through `ui/src/i18n.rs`; every key must exist in all
  five files in `ui/locales` (en, vi, zh, ja, ko).
- `ui/src/types.rs` mirrors `vault-core` types; keep them in step when the
  engine changes.
- Tauri commands use `#[tauri::command(rename_all = "snake_case")]`, and the
  argument names in `ui/src/api.rs` match them.
- How to add a page, a command, a locale or a setting is in
  [`docs/extending.md`](docs/extending.md).
- Code, comments and docs are in English. Commits follow Conventional Commits.
- Branch flow: work branch → `develop` → `staging` → `main`, always by pull
  request. Never push to `develop`, `staging` or `main` directly.
- Before finishing a change run `cargo fmt --all`,
  `cargo clippy -p lumora-vault-ui --target wasm32-unknown-unknown -- -D warnings`,
  `cargo clippy -p lumora-vault-app --all-targets -- -D warnings` and
  `cargo test --workspace`.
