# Lumora Vault

[![develop-ci](https://github.com/TrungPQ15/lumora-vault-app/actions/workflows/develop-ci.yml/badge.svg?branch=develop)](https://github.com/TrungPQ15/lumora-vault-app/actions/workflows/develop-ci.yml)
[![main-release](https://github.com/TrungPQ15/lumora-vault-app/actions/workflows/main-release.yml/badge.svg)](https://github.com/TrungPQ15/lumora-vault-app/actions/workflows/main-release.yml)
[![Release](https://img.shields.io/github/v/release/TrungPQ15/lumora-vault-app?sort=semver)](https://github.com/TrungPQ15/lumora-vault-app/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 2024](https://img.shields.io/badge/rust-2024_edition-orange.svg)
![Tauri 2](https://img.shields.io/badge/tauri-2-24c8db.svg)
![Leptos 0.8](https://img.shields.io/badge/leptos-0.8-ef3939.svg)

**A private AI workspace on your computer.** Ask questions about your own
documents and get answers that cite their sources, and run multi-step agent
workflows on that knowledge. No cloud, no API keys, no account: your files
never leave your machine.

This is the desktop app for macOS, Windows and Linux. It is written in Rust end
to end: a [Leptos](https://leptos.dev) interface compiled to WebAssembly, in a
[Tauri](https://tauri.app) shell that runs the
[Lumora Vault engine](https://github.com/TrungPQ15/lumora-vault) in the same
process.

![Asking a question about a product handbook, with the cited source opened](docs/screenshots/ask-light.png)

<details>
<summary>More screenshots</summary>

![Workflows in the dark theme](docs/screenshots/workflows-dark.png)
![Collections](docs/screenshots/collections-light.png)
![Settings: model runtime, models and answer options](docs/screenshots/settings-light.png)
![The interface in Vietnamese](docs/screenshots/ask-vi.png)

</details>

## Features

- **Ask**: questions over a collection of documents, with streamed answers and
  numbered citations you can open to see the passage and the file.
- **Collections**: add whole folders of Markdown, text, PDF and source code.
  Re-reading a folder only processes changed files.
- **Workflows**: multi-agent pipelines that hand their work from one agent to
  the next, shown live step by step:
  - *Software delivery*: Business Analyst → Solution Architect → Tech Lead →
    Software Engineer → QA Engineer → Reviewer.
  - *Research brief*: Researcher → Writer → Editor.
- **Offline**: models run in [Ollama](https://ollama.com); metadata in SQLite
  and vectors in LanceDB, inside the app's data folder. No Docker, no server.
- **Five languages**: English, Tiếng Việt, 中文, 日本語 and 한국어, with light
  and dark themes.

## Install

No source code or build tools are needed. Download the file for your system from
the [releases page](https://github.com/TrungPQ15/lumora-vault-app/releases) and open it:

| Your system                          | File to download                                      |
| ------------------------------------ | ----------------------------------------------------- |
| Mac with Apple silicon (M1 or newer) | `Lumora.Vault_<version>_aarch64.dmg`                  |
| Mac with an Intel processor          | `Lumora.Vault_<version>_x64.dmg`                      |
| Windows                              | `Lumora.Vault_<version>_x64-setup.exe`, or the `.msi` |
| Ubuntu 24.04, Debian 13 or newer     | `Lumora.Vault_<version>_amd64.deb`                    |
| Fedora, openSUSE                     | `Lumora.Vault-<version>-1.x86_64.rpm`                 |
| Other Linux                          | `Lumora.Vault_<version>_amd64.AppImage`               |

The installers are not signed with a paid developer certificate yet, so the system
asks once before it opens the app:

- **macOS:** drag the app to **Applications** and open it. Close the message, go to
  **System Settings → Privacy & Security** and choose **Open Anyway**.
- **Windows:** choose **More info → Run anyway**.

Then set up the AI models, which also run on your computer:

1. Install [Ollama](https://ollama.com/download) and pull the default models:

   ```sh
   ollama pull qwen3:8b
   ollama pull nomic-embed-text
   ```

2. Open Lumora Vault, create a collection, add a folder and ask a question.
   **Settings** shows whether Ollama is running and lets you choose other
   installed models.

To use Ollama on another address, start the app with
`LUMORA_VAULT_OLLAMA_URL`, for example `http://192.168.1.20:11434`.

## Where data is stored

Everything is kept in the app data folder, and nothing is sent anywhere else
than the Ollama address above:

| System  | Folder                                              |
| ------- | --------------------------------------------------- |
| macOS   | `~/Library/Application Support/com.lumora.vault`    |
| Windows | `%APPDATA%\com.lumora.vault`                        |
| Linux   | `~/.local/share/com.lumora.vault`                   |

Deleting that folder resets the app.

## Build from source

You need Rust 1.100 or newer, the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system,
the WebAssembly target, Trunk and the Tauri CLI:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cargo tauri dev      # run with hot reload
cargo tauri build    # build an installer into target/release/bundle
```

See [docs/architecture.md](docs/architecture.md) for how the pieces fit,
[docs/extending.md](docs/extending.md) to add a page, a command or a language,
and [CONTRIBUTING.md](CONTRIBUTING.md) for the checks to run before a pull
request.

## Branches and releases

Work goes from a branch to `develop`, then `staging`, then `main`, always by
pull request:

```text
feature/…  ──PR──▶  develop  ──PR──▶  staging  ──PR──▶  main  ──▶  vX.Y.Z + installers
   fix/…                                                  │
                    develop  ◀─────────PR (merge back)────┘
```

| Workflow           | Runs on                                    | Does                                                                   |
| ------------------ | ------------------------------------------ | ---------------------------------------------------------------------- |
| `branch-flow.yml`  | pull requests into the three branches      | Fails a pull request that skips a step, such as a feature into `main`  |
| `develop-ci.yml`   | pull requests into and pushes to `develop` | `checks.yml`: format, clippy for WebAssembly and desktop, Trunk build, secret scan, tests |
| `main-pr-ci.yml`   | pull requests into `staging` and `main`    | The same checks, as the release gate                                   |
| `staging-cd.yml`   | pushes to `staging`                        | Builds release-candidate installers for every platform (artifacts), installs and uses the Windows ones, and records a `staging` deployment |
| `windows-check.yml` | `staging-cd.yml`, by hand                 | Installs the app on a clean Windows machine, reads documents into it and asks a question |
| `main-release.yml` | pushes to `main`                           | semantic-release prepares `vX.Y.Z` as a draft; tauri-action attaches the installers; the `production` job then publishes it |

The rulesets in [`.github/rulesets`](.github/rulesets) protect the three
branches; see [CONTRIBUTING.md](CONTRIBUTING.md#branch-rules).

## Project layout

```text
ui/          Leptos interface (WebAssembly), styles, locales, icons
src-tauri/   Tauri shell: window, commands, folder picker, bundling
docs/        Architecture, coding rules, extending, screenshots
.github/     Workflows, rulesets, templates and agent instructions
.agents/     Agent skills (see CLAUDE.md)
```

## Related

- [lumora-vault](https://github.com/TrungPQ15/lumora-vault): the engine
  (`vault-core`) and a local HTTP API for scripts and other tools.

## Support the project

[![Buy me a coffee](docs/buy-me-a-coffee.svg)](https://github.com/sponsors/TrungPQ15?frequency=one-time)

Lumora Vault is free and open source. If it is useful to you:

- buy me a coffee once, or
  [sponsor its development](https://github.com/sponsors/TrungPQ15) every month,
  to fund fixes, testing on every platform and new features;
- star the repository, or tell someone who needs a private AI workspace;
- report bugs and suggest ideas in the
  [issues](https://github.com/TrungPQ15/lumora-vault-app/issues).

## License

[MIT](LICENSE)
