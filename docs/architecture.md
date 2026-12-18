# Architecture

Lumora Vault is one process. The interface, the engine and the storage all run
inside the desktop app; only the language models run in a separate local
program, Ollama.

```text
┌──────────────────────── Lumora Vault (one process) ───────────────────────┐
│  WebView                                                                   │
│  ┌───────────────────────────┐   invoke / Channel   ┌────────────────────┐ │
│  │ ui (Leptos → WebAssembly) │ ───────────────────▶ │ src-tauri commands │ │
│  └───────────────────────────┘ ◀─── streamed events └─────────┬──────────┘ │
│                                                               │            │
│                                              vault-core (Rust library)     │
│                                     SQLite (metadata) · LanceDB (vectors)  │
└───────────────────────────────────────────────────────────────┼────────────┘
                                                                │ HTTP, localhost
                                                         Ollama (models)
```

## Interface (`ui/`)

- Leptos 0.8 in client-side rendering mode, built by Trunk into `ui/dist`.
- `api.rs` is the only module that talks to the shell. It calls
  `window.__TAURI__.core.invoke`; commands that stream (reading a folder,
  answering, running a workflow) pass a `Channel` whose messages update signals
  as they arrive.
- `types.rs` mirrors the engine's serialised types, because the engine itself
  cannot be compiled to WebAssembly.
- `i18n.rs` loads the five catalogues in `ui/locales` at compile time. A test
  checks that every locale has the same keys and placeholders.
- `markdown.rs` renders answers with `pulldown-cmark`, escaping raw HTML and
  keeping only `http`, `https` and `mailto` links.
- `styles.css` uses the Lumora design tokens, with a dark theme that follows
  the system setting.

## Shell (`src-tauri/`)

- `lib.rs` opens the vault in the app data folder when the app starts and
  registers the commands.
- `commands.rs` wraps `vault_core::Vault` methods one to one and turns engine
  errors into `{ code, message }`, which the interface shows in the user's
  language.
- The content security policy only allows the app's own files and Tauri IPC;
  the interface cannot reach the network.

## Engine

`vault-core` comes from the
[lumora-vault](https://github.com/TrungPQ15/lumora-vault) repository by git tag.
It reads documents, splits and embeds them, stores vectors and metadata,
answers questions with citations and runs agent workflows. See that
repository's architecture notes for details.
