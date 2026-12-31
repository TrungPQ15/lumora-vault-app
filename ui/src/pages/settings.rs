//! Settings: models, retrieval and the local runtime.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::app::use_app;
use crate::i18n::{Locale, use_i18n};
use crate::icons::{Icon, Svg};
use crate::types::Settings;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();
    let settings = RwSignal::new(None::<Settings>);
    let saving = RwSignal::new(false);

    spawn_local(async move {
        match api::get_settings().await {
            Ok(saved) => settings.set(Some(saved)),
            Err(error) => state.fail(error),
        }
    });
    state.refresh_runtime();

    let save = move || {
        let Some(current) = settings.get_untracked() else {
            return;
        };
        saving.set(true);
        spawn_local(async move {
            match api::save_settings(&current).await {
                Ok(saved) => {
                    settings.set(Some(saved));
                    state.inform(i18n.t("settings.saved"));
                }
                Err(error) => state.fail(error),
            }
            saving.set(false);
        });
    };

    let sponsor = move |_| {
        spawn_local(async move {
            if let Err(error) = api::open_sponsor_page().await {
                state.fail(error);
            }
        });
    };

    // Installed models of one kind, always including the current choice.
    let model_options = move |embedding: bool, current: String| {
        let mut names: Vec<String> = state
            .runtime
            .get()
            .map(|r| {
                r.models
                    .into_iter()
                    .filter(|m| m.embedding == embedding)
                    .map(|m| m.name)
                    .collect()
            })
            .unwrap_or_default();
        if !current.is_empty() && !names.contains(&current) {
            names.insert(0, current);
        }
        names
            .into_iter()
            .map(|name| view! { <option value=name.clone()>{name.clone()}</option> })
            .collect_view()
    };

    view! {
        <div class="page narrow">
            <header class="page-header">
                <div>
                    <h1>{move || i18n.t("settings.title")}</h1>
                    <p class="muted">{move || i18n.t("settings.subtitle")}</p>
                </div>
            </header>

            <section class="panel">
                <header class="panel-header">
                    <h2>{move || i18n.t("settings.runtime")}</h2>
                    <button class="ghost" on:click=move |_| state.refresh_runtime()>
                        <Svg icon=Icon::Refresh size=14 />
                        {move || i18n.t("runtime.recheck")}
                    </button>
                </header>
                {move || match state.runtime.get() {
                    None => view! { <p class="muted">{i18n.t("runtime.checking")}</p> }.into_any(),
                    Some(status) if status.reachable => {
                        view! {
                            <p>
                                <span class="dot dot-ok" aria-hidden="true"></span>
                                {i18n.tf(
                                    "settings.runtime_ok",
                                    &[("url", status.url.clone()), ("count", status.models.len().to_string())],
                                )}
                            </p>
                        }
                            .into_any()
                    }
                    Some(status) => {
                        view! {
                            <div class="callout warning">
                                <p>
                                    <span class="dot dot-error" aria-hidden="true"></span>
                                    {i18n.tf("settings.runtime_missing", &[("url", status.url.clone())])}
                                </p>
                                <ol class="setup-steps">
                                    <li>{i18n.t("settings.step_install")}</li>
                                    <li>
                                        {i18n.t("settings.step_pull")}
                                        <pre><code>"ollama pull qwen3:8b\nollama pull nomic-embed-text"</code></pre>
                                    </li>
                                    <li>{i18n.t("settings.step_retry")}</li>
                                </ol>
                            </div>
                        }
                            .into_any()
                    }
                }}
            </section>

            {move || {
                settings
                    .get()
                    .map(|current| {
                        let chat = current.chat_model.clone();
                        let embed = current.embedding_model.clone();
                        view! {
                            <form
                                class="panel form"
                                on:submit=move |ev| {
                                    ev.prevent_default();
                                    save();
                                }
                            >
                                <h2>{i18n.t("settings.models")}</h2>
                                <label class="field">
                                    <span>{i18n.t("settings.chat_model")}</span>
                                    <select
                                        prop:value=chat.clone()
                                        on:change=move |ev| {
                                            let value = event_target_value(&ev);
                                            settings.update(|s| if let Some(s) = s { s.chat_model = value });
                                        }
                                    >
                                        {model_options(false, chat.clone())}
                                    </select>
                                    <small class="muted">{i18n.t("settings.chat_model_help")}</small>
                                </label>
                                <label class="field">
                                    <span>{i18n.t("settings.embedding_model")}</span>
                                    <select
                                        prop:value=embed.clone()
                                        on:change=move |ev| {
                                            let value = event_target_value(&ev);
                                            settings.update(|s| if let Some(s) = s { s.embedding_model = value });
                                        }
                                    >
                                        {model_options(true, embed.clone())}
                                    </select>
                                    <small class="muted">{i18n.t("settings.embedding_model_help")}</small>
                                </label>
                                <h2>{i18n.t("settings.answers")}</h2>
                                <label class="field">
                                    <span>{i18n.tf("settings.top_k", &[("value", current.top_k.to_string())])}</span>
                                    <input
                                        type="range"
                                        min="1"
                                        max="20"
                                        step="1"
                                        prop:value=current.top_k.to_string()
                                        on:input=move |ev| {
                                            if let Ok(value) = event_target_value(&ev).parse::<u32>() {
                                                settings.update(|s| if let Some(s) = s { s.top_k = value });
                                            }
                                        }
                                    />
                                    <small class="muted">{i18n.t("settings.top_k_help")}</small>
                                </label>
                                <label class="field">
                                    <span>
                                        {i18n.tf("settings.temperature", &[("value", format!("{:.1}", current.temperature))])}
                                    </span>
                                    <input
                                        type="range"
                                        min="0"
                                        max="2"
                                        step="0.1"
                                        prop:value=current.temperature.to_string()
                                        on:input=move |ev| {
                                            if let Ok(value) = event_target_value(&ev).parse::<f32>() {
                                                settings.update(|s| if let Some(s) = s { s.temperature = value });
                                            }
                                        }
                                    />
                                    <small class="muted">{i18n.t("settings.temperature_help")}</small>
                                </label>
                                <div class="row end">
                                    <button type="submit" class="primary" disabled=move || saving.get()>
                                        {i18n.t("settings.save")}
                                    </button>
                                </div>
                            </form>
                        }
                    })
            }}

            <section class="panel">
                <h2>{move || i18n.t("settings.language")}</h2>
                <div class="chips" role="radiogroup" aria-label=move || i18n.t("settings.language")>
                    {Locale::ALL
                        .into_iter()
                        .map(|locale| {
                            view! {
                                <button
                                    class="chip"
                                    role="radio"
                                    aria-checked=move || (i18n.locale.get() == locale).to_string()
                                    class:active=move || i18n.locale.get() == locale
                                    on:click=move |_| i18n.set(locale)
                                >
                                    {locale.label()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </section>

            <section class="panel">
                <h2>{move || i18n.t("settings.about")}</h2>
                <p>{move || i18n.t("settings.about_body")}</p>
                <p class="muted small">
                    {move || i18n.tf("settings.version", &[("version", env!("CARGO_PKG_VERSION").to_owned())])}
                </p>
                <div class="row">
                    <button class="secondary" aria-describedby="support-hint" on:click=sponsor>
                        <Svg icon=Icon::Heart size=16 />
                        {move || i18n.t("support.action")}
                    </button>
                </div>
                <p class="muted small" id="support-hint">{move || i18n.t("support.hint")}</p>
            </section>
        </div>
    }
}
