# Lumora Vault app coding rules

Read [`../AGENTS.md`](../AGENTS.md) first. These rules apply to every change.

## Boundaries

- `ui` presents; `src-tauri` connects; `vault-core` (in the `lumora-vault`
  repository) decides. Do not put document, model or storage logic in this
  repository.
- `ui/src/api.rs` is the only module that calls the shell. Pages call `api`,
  never `invoke` directly.
- Commands in `src-tauri/src/commands.rs` stay one-to-one wrappers of `Vault`
  methods and return `{ code, message }` errors.

## Local first and privacy

- No network access from the interface: the content security policy allows the
  app's own files and Tauri IPC only. Do not add fonts, scripts, images or
  analytics from the internet.
- Answers are Markdown from a model: render them only through
  `ui/src/markdown.rs`, which escapes raw HTML and allows only `http`, `https`
  and `mailto` links.
- Do not log document text, questions or answers.

## Interface

- Every visible text comes from the locale files, in all five languages.
- Use the tokens in `ui/styles.css` (colours, radius, spacing) and support the
  light and dark themes.
- Controls have a visible label or an `aria-label`, work with the keyboard and
  show focus. Streaming regions use `aria-live` or `aria-busy`.
- Show loading, empty and error states; never leave a blank screen.

## Rust

- Edition 2024, the latest stable Rust, `cargo fmt` and no clippy warnings for
  both the WebAssembly and the desktop target (`-D warnings` in CI).
- No `unwrap` or `expect` outside tests and start-up code.
- Use the latest version of a dependency; declare it once.

## Tests

- Pure logic (formatting, Markdown, translations, type decoding) has unit tests
  that run natively with `cargo test`.
- Commands have tests for their error mapping.
- Check interface changes in light and dark themes and in at least two
  languages, and add a screenshot to the pull request.

## Commits, branches and releases

- Conventional Commits; the version is computed from them.
- Work branch → `develop` → `staging` → `main`, always by pull request; see
  [CONTRIBUTING.md](../CONTRIBUTING.md#branch-flow).
- Never commit secrets, `.env` files or personal data. CI scans every pull
  request with gitleaks.
