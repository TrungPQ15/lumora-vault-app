# Security policy

## Reporting a vulnerability

Please report security issues privately through
[GitHub security advisories](https://github.com/TrungPQ15/lumora-vault-app/security/advisories/new)
rather than in a public issue. You will get an answer within a week.

## Scope and assumptions

- Lumora Vault is a single-user desktop app. It opens no network port; the
  interface talks to the engine through Tauri IPC only.
- The content security policy allows the app's own files and IPC only, and
  answers are rendered with raw HTML escaped, so text in a document cannot run
  script in the app.
- The app sends document text to the Ollama address it is configured with
  (`http://127.0.0.1:11434` by default). Point it only at an Ollama you trust.
- **Support the project**, under **Settings**, opens the sponsor page on GitHub in
  your browser when you press it. Only that fixed address is given to the system.
- Documents, vectors and conversations are stored unencrypted in the app data
  folder. Protect it with your operating system's disk encryption.
