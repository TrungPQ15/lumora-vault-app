# Extending the desktop app

The app is a thin layer over the engine. Behaviour (reading documents,
answering, workflows, storage) belongs in
[lumora-vault](https://github.com/TrungPQ15/lumora-vault); this repository
presents it. Each change below touches a small, predictable set of files.

| You want to…                     | Files                                                                           |
| -------------------------------- | ------------------------------------------------------------------------------- |
| Call a new engine feature        | `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `ui/src/api.rs`, `ui/src/types.rs` |
| Add a page                       | `ui/src/pages/<page>.rs`, `ui/src/pages/mod.rs`, `ui/src/app.rs`, `ui/src/icons.rs` |
| Add or change visible text       | `ui/locales/{en,vi,zh,ja,ko}.json`                                              |
| Add a language                   | `ui/src/i18n.rs`, `ui/locales/<code>.json`                                       |
| Change colours or spacing        | the tokens at the top of `ui/styles.css`                                         |
| Allow a new desktop capability   | `src-tauri/capabilities/default.json`, `src-tauri/Cargo.toml`                    |

## Call a new engine feature

1. Update `vault-core` in `src-tauri/Cargo.toml` to the tag that has it.
2. Add a command in `src-tauri/src/commands.rs`. Keep it a one-to-one wrapper:

   ```rust
   #[tauri::command(rename_all = "snake_case")]
   pub async fn rename_collection(
       vault: State<'_, Vault>,
       id: String,
       name: String,
   ) -> CommandResult<Collection> {
       Ok(vault.rename_collection(&id, &name).await?)
   }
   ```

   For streamed results, take an `on_event: Channel<Event>` argument and send
   each event to it, like `ask` or `run_workflow`.
3. Register it in `generate_handler!` in `src-tauri/src/lib.rs`.
4. Mirror any new type in `ui/src/types.rs` (the engine does not compile to
   WebAssembly) and add the call in `ui/src/api.rs`, with argument names in
   `snake_case` exactly as in the command:

   ```rust
   pub async fn rename_collection(id: &str, name: &str) -> ApiResult<Collection> {
       #[derive(Serialize)]
       struct Args<'a> { id: &'a str, name: &'a str }
       call("rename_collection", &Args { id, name }).await
   }
   ```

5. Errors arrive as `ApiError { code, message }`. Show them through
   `AppState::fail`, which translates the code with `describe_error`. A new
   error code needs an `error.<code>` key in the five locale files.

## Add a page

1. Write the component in `ui/src/pages/<page>.rs` and export it from
   `ui/src/pages/mod.rs`.
2. Add a variant to `Page` in `ui/src/app.rs`, with its label key and icon, add
   it to `Page::ALL` and to the `match` that renders the current page.
3. Add an icon to `ui/src/icons.rs` if none fits (Lucide paths, 24×24).
4. Add the label and every text of the page to the five locale files.

Use `use_i18n()` for text and `use_app()` for shared state (collections, the
Ollama status, notices). Load data with `spawn_local` and keep loading, empty
and error states visible.

## Text and languages

Every visible string is a key in `ui/locales/*.json`; `{name}` placeholders are
filled with `i18n.tf`. The tests fail when a locale misses a key or a
placeholder, so a new key must be added to all five files at once.

To add a language, add a variant to `Locale` in `ui/src/i18n.rs` (code, native
name, catalogue) and a complete `ui/locales/<code>.json`.

## Desktop capabilities

The shell only has the permissions in `src-tauri/capabilities/default.json`
plus the folder picker and "show in folder". A new plugin needs its crate in
`src-tauri/Cargo.toml`, `.plugin(...)` in `lib.rs` and the narrowest permission
in the capability file. Keep the content security policy in
`src-tauri/tauri.conf.json` closed to the network.
