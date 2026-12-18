# Claude Code guide: lumora-vault-app

@AGENTS.md

## Claude Code specifics

- Read `docs/coding-rules.md` before editing and `docs/extending.md` before
  adding a page, a command, a locale or a setting.
- `.github/instructions/agent-tooling.instructions.md` applies to Claude Code
  as well; it explains the installed tooling and its limits.

### Skills

Skills are installed under `.agents/skills/` for the skills installer and
Copilot. Claude Code does not discover that folder automatically. When a
task matches, read the skill's `SKILL.md` explicitly before working:

- [`design-taste-frontend`](.agents/skills/design-taste-frontend/SKILL.md): visual design quality for UI changes
- [`lumora-design-reference`](.agents/skills/lumora-design-reference/SKILL.md): Lumora design references
- [`playwright-cli`](.agents/skills/playwright-cli/SKILL.md): browser verification of UI flows
- [`web-design-guidelines`](.agents/skills/web-design-guidelines/SKILL.md): accessibility and UX review
- [`writing-guidelines`](.agents/skills/writing-guidelines/SKILL.md): documentation and prose review

## Validation

Run the smallest relevant subset after code or configuration changes and
report the results. Documentation-only changes need no build.

```bash
cargo fmt --all
cargo clippy -p lumora-vault-ui --target wasm32-unknown-unknown -- -D warnings
(cd ui && trunk build)
cargo clippy -p lumora-vault-app --all-targets -- -D warnings
cargo test --workspace
```

For interface changes, check the screen in `cargo tauri dev` (or `trunk serve`
in `ui/` with a mocked `window.__TAURI__`) in light and dark themes and at
least two languages.

## Never without an explicit request

- `git commit`, `git push`, or opening and merging pull requests. Leave
  changes for human review.
- Pushing to `develop`, `staging` or `main` directly, or changing rulesets.
- Publishing releases or signing installers.
