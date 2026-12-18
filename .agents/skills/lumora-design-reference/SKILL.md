---
name: lumora-design-reference
description: "Use when researching DESIGN.md references, visual direction, typography, spacing, color, or layout for Lumora frontend UI. Integrates voltagent/awesome-design-md without replacing the existing design system."
---

# Lumora design references

1. Read the project's `AGENTS.md`, `docs/coding-rules.md`, and existing UI tokens
   and shared controls before proposing a visual change.
2. Consult the public [awesome-design-md collection](https://github.com/voltagent/awesome-design-md)
   when the task needs design research. This repository is a reference catalog,
   not an npm library or an upstream agent skill. This local skill integrates it.
3. Select only references relevant to the requested screen. Extract general
   principles of hierarchy, spacing, typography, contrast, and responsive layout;
   do not copy another product's branding, proprietary content, or assets.
4. Map suggestions to the Lumora tokens in `ui/styles.css` and the existing
   Leptos components in `ui/src`. Keep engine behaviour in `vault-core`.
   Do not adopt a foreign `DESIGN.md`, change themes, add dependencies, or redesign
   unrelated screens without explicit user approval.
5. For implementation or review, load the installed `design-taste-frontend` and
   `web-design-guidelines` skills as appropriate. For dashboards/settings/admin
   screens, read Taste's `references/app-screens.md`, not its marketing-page run.
6. Validate applicable keyboard/focus behavior, contrast, reduced motion, and
   responsive layouts in `trunk serve` or `cargo tauri dev`. Report which
   checks actually ran and any unavailable browser/network prerequisites.

Fetch public references only. Never upload private code, screenshots, prompts,
credentials, or internal URLs. Do not download unlicensed assets. If the catalog
is unavailable, report it and use existing local design guidance instead.
