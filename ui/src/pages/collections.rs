//! Collections: create them, read folders into them, review their documents.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::app::use_app;
use crate::format::{self, bytes, date};
use crate::i18n::use_i18n;
use crate::icons::{Icon, Svg};
use crate::types::{CollectionSummary, Document, IngestProgress, IngestReport};

#[component]
pub fn CollectionsPage() -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();
    let name = RwSignal::new(String::new());
    let selected = RwSignal::new(None::<String>);
    let creating = RwSignal::new(false);
    // Only the id and the name, not the counts: they change when a folder has been read, and building the
    // panel again at that moment would throw away the report it is about to show.
    let open = Memo::new(move |_| {
        let id = selected.get()?;
        state.collections.with(|all| {
            all.iter()
                .find(|c| c.id == id)
                .map(|c| (c.id.clone(), c.name.clone()))
        })
    });

    let create = move || {
        let value = name.get_untracked().trim().to_owned();
        if value.is_empty() || creating.get_untracked() {
            return;
        }
        creating.set(true);
        spawn_local(async move {
            match api::create_collection(&value).await {
                Ok(collection) => {
                    name.set(String::new());
                    selected.set(Some(collection.id));
                    state.refresh_collections();
                }
                Err(error) => state.fail(error),
            }
            creating.set(false);
        });
    };

    view! {
        <div class="page">
            <header class="page-header">
                <div>
                    <h1>{move || i18n.t("collections.title")}</h1>
                    <p class="muted">{move || i18n.t("collections.subtitle")}</p>
                </div>
                <form
                    class="row"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        create();
                    }
                >
                    <label class="sr-only" for="new-collection">{move || i18n.t("collections.name")}</label>
                    <input
                        id="new-collection"
                        maxlength="80"
                        placeholder=move || i18n.t("collections.name_placeholder")
                        prop:value=move || name.get()
                        on:input=move |ev| name.set(event_target_value(&ev))
                    />
                    <button
                        type="submit"
                        class="primary"
                        disabled=move || creating.get() || name.get().trim().is_empty()
                    >
                        <Svg icon=Icon::Plus />
                        {move || i18n.t("collections.create")}
                    </button>
                </form>
            </header>

            <Show
                when=move || !state.collections.get().is_empty()
                fallback=move || {
                    view! {
                        <div class="empty">
                            <h2>{i18n.t("collections.empty_title")}</h2>
                            <p class="muted">{i18n.t("collections.empty_body")}</p>
                        </div>
                    }
                }
            >
                <div class="grid">
                    <For
                        each=move || state.collections.get()
                        key=|c| (c.id.clone(), c.document_count, c.chunk_count, c.name.clone())
                        children=move |collection| view! { <CollectionCard collection selected /> }
                    />
                </div>
            </Show>

            {move || {
                open.get().map(|(id, name)| view! { <CollectionDetail id name selected /> })
            }}
        </div>
    }
}

#[component]
fn CollectionCard(
    collection: CollectionSummary,
    selected: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let id = collection.id.clone();
    let is_selected = move || selected.get().as_deref() == Some(id.as_str());
    let select_id = collection.id.clone();
    view! {
        <button
            class="card collection-card"
            class:active=is_selected
            on:click=move |_| selected.set(Some(select_id.clone()))
        >
            <span class="card-icon"><Svg icon=Icon::Library size=20 /></span>
            <strong>{collection.name.clone()}</strong>
            <span class="muted small">
                {move || {
                    i18n.tf(
                        "collections.counts",
                        &[
                            ("documents", collection.document_count.to_string()),
                            ("chunks", collection.chunk_count.to_string()),
                        ],
                    )
                }}
            </span>
            <span class="muted small">{collection.embedding_model.clone()}</span>
        </button>
    }
}

#[component]
fn CollectionDetail(id: String, name: String, selected: RwSignal<Option<String>>) -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();
    let documents = RwSignal::new(Vec::<Document>::new());
    let progress = RwSignal::new(None::<IngestProgress>);
    let report = RwSignal::new(None::<IngestReport>);
    let ingesting = RwSignal::new(false);
    let id = StoredValue::new(id);

    let load_documents = move || {
        spawn_local(async move {
            match api::list_documents(&id.get_value()).await {
                Ok(list) => documents.set(list),
                Err(error) => state.fail(error),
            }
        });
    };
    load_documents();

    let add_folder = move |_| {
        if ingesting.get_untracked() {
            return;
        }
        spawn_local(async move {
            let folder = match api::pick_folder().await {
                Ok(Some(folder)) => folder,
                Ok(None) => return,
                Err(error) => return state.fail(error),
            };
            ingesting.set(true);
            report.set(None);
            progress.set(None);
            let result =
                api::ingest(&id.get_value(), &folder, move |p| progress.set(Some(p))).await;
            match result {
                Ok(done) => report.set(Some(done)),
                Err(error) => state.fail(error),
            }
            ingesting.set(false);
            progress.set(None);
            load_documents();
            state.refresh_collections();
        });
    };

    let delete_collection = move |_| {
        let confirmed = web_sys::window()
            .and_then(|w| {
                w.confirm_with_message(&i18n.t("collections.delete_confirm"))
                    .ok()
            })
            .unwrap_or(false);
        if !confirmed {
            return;
        }
        spawn_local(async move {
            match api::delete_collection(&id.get_value()).await {
                Ok(()) => {
                    selected.set(None);
                    state.refresh_collections();
                }
                Err(error) => state.fail(error),
            }
        });
    };

    let remove_document = move |document_id: String| {
        spawn_local(async move {
            match api::delete_document(&id.get_value(), &document_id).await {
                Ok(()) => {
                    load_documents();
                    state.refresh_collections();
                }
                Err(error) => state.fail(error),
            }
        });
    };

    view! {
        <section class="panel">
            <header class="panel-header">
                <h2>{name}</h2>
                <div class="row">
                    <button class="primary" on:click=add_folder disabled=move || ingesting.get()>
                        <Svg icon=Icon::Folder />
                        {move || i18n.t("collections.add_folder")}
                    </button>
                    <button class="danger ghost" on:click=delete_collection>
                        <Svg icon=Icon::Trash />
                        {move || i18n.t("collections.delete")}
                    </button>
                </div>
            </header>
            <p class="muted small">{move || i18n.t("collections.supported")}</p>

            {move || {
                progress
                    .get()
                    .map(|p| {
                        let percent = (p.processed * 100).checked_div(p.total).unwrap_or(0);
                        view! {
                            <div class="progress-block" role="status">
                                <div class="row space">
                                    <span>
                                        {i18n.tf(
                                            "ingest.progress",
                                            &[("processed", p.processed.to_string()), ("total", p.total.to_string())],
                                        )}
                                    </span>
                                    <span class="muted small path">{format::path(&p.current)}</span>
                                </div>
                                <progress max="100" value=percent></progress>
                            </div>
                        }
                    })
            }}
            <Show when=move || ingesting.get() && progress.get().is_none()>
                <p class="muted" role="status">{move || i18n.t("ingest.scanning")}</p>
            </Show>

            {move || {
                report
                    .get()
                    .map(|r| {
                        let failed = r.failed.clone();
                        view! {
                            <div class="callout" role="status">
                                <p>
                                    {i18n.tf(
                                        "ingest.report",
                                        &[
                                            ("added", r.added.to_string()),
                                            ("updated", r.updated.to_string()),
                                            ("unchanged", r.unchanged.to_string()),
                                            ("removed", r.removed.to_string()),
                                            ("chunks", r.chunks.to_string()),
                                        ],
                                    )}
                                </p>
                                <Show when={
                                    let empty = failed.is_empty();
                                    move || !empty
                                }>
                                    <details>
                                        <summary>
                                            {i18n.tf("ingest.failed", &[("count", r.failed.len().to_string())])}
                                        </summary>
                                        <ul class="failures">
                                            {r
                                                .failed
                                                .iter()
                                                .map(|f| {
                                                    view! {
                                                        <li>
                                                            <code>{format::path(&f.path)}</code>
                                                            <span class="muted small">{f.reason.clone()}</span>
                                                        </li>
                                                    }
                                                })
                                                .collect_view()}
                                        </ul>
                                    </details>
                                </Show>
                            </div>
                        }
                    })
            }}

            <Show
                when=move || !documents.get().is_empty()
                fallback=move || view! { <p class="muted">{i18n.t("collections.no_documents")}</p> }
            >
                <table class="table">
                    <thead>
                        <tr>
                            <th scope="col">{move || i18n.t("documents.title")}</th>
                            <th scope="col">{move || i18n.t("documents.size")}</th>
                            <th scope="col">{move || i18n.t("documents.chunks")}</th>
                            <th scope="col">{move || i18n.t("documents.added")}</th>
                            <th scope="col"><span class="sr-only">{move || i18n.t("common.actions")}</span></th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || documents.get()
                            key=|d| (d.id.clone(), d.ingested_at.clone())
                            children=move |document| {
                                let document_id = document.id.clone();
                                view! {
                                    <tr>
                                        <td>
                                            <div class="doc-title">{document.title.clone()}</div>
                                            <div class="muted small path" title=format::path(&document.path)>
                                                {format::path(&document.path)}
                                            </div>
                                        </td>
                                        <td class="nowrap">{bytes(document.bytes)}</td>
                                        <td>{document.chunk_count}</td>
                                        <td class="nowrap">{date(&document.ingested_at)}</td>
                                        <td>
                                            <button
                                                class="ghost icon-button"
                                                aria-label=move || i18n.t("documents.remove")
                                                title=move || i18n.t("documents.remove")
                                                on:click=move |_| remove_document(document_id.clone())
                                            >
                                                <Svg icon=Icon::Trash size=14 />
                                            </button>
                                        </td>
                                    </tr>
                                }
                            }
                        />
                    </tbody>
                </table>
            </Show>
        </section>
    }
}
