## What changed

<!-- A short description of the change and why it is needed. Add a screenshot for interface changes. -->

## Branch flow

<!-- work branch -> develop -> staging -> main. The branch-flow check fails other directions. -->

- [ ] Targets the right branch (`develop` for changes, `staging` or `main` only to promote a release)
- [ ] Title follows Conventional Commits (`feat: …`, `fix: …`, `docs: …`)

## How it was tested

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy -p lumora-vault-ui --target wasm32-unknown-unknown -- -D warnings`
- [ ] `cargo clippy -p lumora-vault-app --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] Checked in `cargo tauri dev`, light and dark themes, two languages
- [ ] New text added to all five locale files
