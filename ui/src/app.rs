//! The application shell: navigation, shared state and notices.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, ApiError};
use crate::i18n::{I18n, Locale, describe_error, use_i18n};
use crate::icons::{Icon, Svg};
use crate::pages::{AskPage, CollectionsPage, SettingsPage, WorkflowsPage};
use crate::types::{CollectionSummary, RuntimeStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Ask,
    Collections,
    Workflows,
    Settings,
}

impl Page {
    const ALL: [Page; 4] = [
        Self::Ask,
        Self::Collections,
        Self::Workflows,
        Self::Settings,
    ];

    fn label_key(self) -> &'static str {
        match self {
            Self::Ask => "nav.ask",
            Self::Collections => "nav.collections",
            Self::Workflows => "nav.workflows",
            Self::Settings => "nav.settings",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Ask => Icon::Chat,
            Self::Collections => Icon::Library,
            Self::Workflows => Icon::Workflow,
            Self::Settings => Icon::Settings,
        }
    }
}

/// State shared by every page.
#[derive(Clone, Copy)]
pub struct AppState {
    pub page: RwSignal<Page>,
    pub collections: RwSignal<Vec<CollectionSummary>>,
    pub runtime: RwSignal<Option<RuntimeStatus>>,
    pub notice: RwSignal<Option<Notice>>,
    pub i18n: I18n,
}

/// A message shown at the top of the window.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub text: String,
    pub error: bool,
}

impl AppState {
    pub fn refresh_collections(self) {
        spawn_local(async move {
            match api::list_collections().await {
                Ok(list) => self.collections.set(list),
                Err(error) => self.fail(error),
            }
        });
    }

    pub fn refresh_runtime(self) {
        spawn_local(async move {
            if let Ok(status) = api::runtime_status().await {
                self.runtime.set(Some(status));
            }
        });
    }

    /// Show an error from the shell in the interface language.
    pub fn fail(self, error: ApiError) {
        let text = describe_error(
            self.i18n.locale.get_untracked(),
            &error.code,
            &error.message,
        );
        self.notice.set(Some(Notice { text, error: true }));
    }

    pub fn inform(self, text: String) {
        self.notice.set(Some(Notice { text, error: false }));
    }
}

pub fn use_app() -> AppState {
    expect_context::<AppState>()
}

#[component]
pub fn App() -> impl IntoView {
    let i18n = I18n::load();
    provide_context(i18n);
    i18n.set(i18n.locale.get_untracked());

    let state = AppState {
        page: RwSignal::new(Page::Ask),
        collections: RwSignal::new(Vec::new()),
        runtime: RwSignal::new(None),
        notice: RwSignal::new(None),
        i18n,
    };
    provide_context(state);
    state.refresh_collections();
    state.refresh_runtime();

    view! {
        <div class="shell">
            <Sidebar />
            <main class="content">
                <NoticeBar />
                {move || match state.page.get() {
                    Page::Ask => view! { <AskPage /> }.into_any(),
                    Page::Collections => view! { <CollectionsPage /> }.into_any(),
                    Page::Workflows => view! { <WorkflowsPage /> }.into_any(),
                    Page::Settings => view! { <SettingsPage /> }.into_any(),
                }}
            </main>
        </div>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();

    let runtime_label = move || match state.runtime.get() {
        None => i18n.t("runtime.checking"),
        Some(status) if status.reachable => i18n.t("runtime.connected"),
        Some(_) => i18n.t("runtime.offline"),
    };
    let runtime_class = move || match state.runtime.get() {
        Some(status) if status.reachable => "dot dot-ok",
        Some(_) => "dot dot-error",
        None => "dot",
    };

    view! {
        <nav class="sidebar" aria-label=move || i18n.t("nav.label")>
            <div class="brand">
                <img src="logo.svg" alt="" width="28" height="28" />
                <div>
                    <strong>"Lumora Vault"</strong>
                    <span class="muted small">{move || i18n.t("brand.tagline")}</span>
                </div>
            </div>
            <ul class="nav">
                {Page::ALL
                    .into_iter()
                    .map(|page| {
                        view! {
                            <li>
                                <button
                                    class="nav-item"
                                    class:active=move || state.page.get() == page
                                    aria-current=move || {
                                        (state.page.get() == page).then_some("page")
                                    }
                                    on:click=move |_| state.page.set(page)
                                >
                                    <Svg icon=page.icon() />
                                    {move || i18n.t(page.label_key())}
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <div class="sidebar-footer">
                <button
                    class="runtime"
                    title=move || i18n.t("runtime.recheck")
                    on:click=move |_| state.refresh_runtime()
                >
                    <span class=runtime_class aria-hidden="true"></span>
                    {runtime_label}
                </button>
                <label class="field compact">
                    <span class="sr-only">{move || i18n.t("settings.language")}</span>
                    <select
                        on:change=move |ev| {
                            if let Some(locale) = Locale::from_code(&event_target_value(&ev)) {
                                i18n.set(locale);
                            }
                        }
                        prop:value=move || i18n.locale.get().code()
                    >
                        {Locale::ALL
                            .into_iter()
                            .map(|l| view! { <option value=l.code()>{l.label()}</option> })
                            .collect_view()}
                    </select>
                </label>
                <p class="muted small privacy">{move || i18n.t("brand.private")}</p>
            </div>
        </nav>
    }
}

#[component]
fn NoticeBar() -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();
    view! {
        <Show when=move || state.notice.get().is_some()>
            {move || {
                state
                    .notice
                    .get()
                    .map(|notice| {
                        view! {
                            <div
                                class="notice"
                                class:notice-error=notice.error
                                role=if notice.error { "alert" } else { "status" }
                            >
                                <span>{notice.text}</span>
                                <button
                                    class="ghost"
                                    aria-label=move || i18n.t("common.dismiss")
                                    on:click=move |_| state.notice.set(None)
                                >
                                    "✕"
                                </button>
                            </div>
                        }
                    })
            }}
        </Show>
    }
}
