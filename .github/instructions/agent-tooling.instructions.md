---
description: "Project-local agent skills for the Lumora Vault desktop app: Leptos interface, Tauri shell, accessibility, design research and browser checks."
applyTo: "**/*.{rs,toml,json,css,html,md,yml}"
---

# Agent tooling

Read [project rules](../../AGENTS.md) and [coding rules](../../docs/coding-rules.md)
first. These tools guide the agent; they are not application dependencies.

Load the relevant skill from [installed skills](../../.agents/skills/):

| Task                           | Skill folder              |
| ------------------------------ | ------------------------- |
| UI design or polish            | `design-taste-frontend`   |
| Accessibility and UX review    | `web-design-guidelines`   |
| Browser verification           | `playwright-cli`          |
| DESIGN.md research             | `lumora-design-reference` |
| Requested documentation review | `writing-guidelines`      |

The React-specific advice in these skills does not apply directly: the
interface is Leptos. Apply the design, accessibility and UX principles, and
express them with Leptos signals and the tokens in `ui/styles.css`.

For browser checks, run `trunk serve` in `ui/` and inject a mocked
`window.__TAURI__` (an `invoke` that returns sample data and a `Channel`
class), or use `cargo tauri dev`. For browser commands, replace upstream
`playwright-cli` with `npx --yes @playwright/cli@0.1.22`. Keep screenshots,
traces and sample data outside source control, except screenshots chosen for
`docs/screenshots`.

Preserve Lumora tokens, localization and existing behaviour. External design
directions are optional references, not permission to redesign. Do not upgrade
dependencies or enable experimental features without approval; when you do
upgrade, use the latest release. Do not upload private code, documents,
prompts, screenshots, tokens or URLs to external services.

Upstream sources and hashes are recorded in [skills-lock.json](../../skills-lock.json).
From this project root, inspect with
`DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 npx --yes skills@1.7.4 list`.
Keep locally authored `lumora-design-reference` separate from upstream updates.
