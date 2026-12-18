//! Ask: conversations with answers grounded in a collection.

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::app::{Page, use_app};
use crate::i18n::use_i18n;
use crate::icons::{Icon, Svg};
use crate::markdown;
use crate::types::{AskEvent, AskRequest, Citation, Conversation, Message, Role};

#[component]
pub fn AskPage() -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();

    let conversations = RwSignal::new(Vec::<Conversation>::new());
    let active = RwSignal::new(None::<String>);
    let messages = RwSignal::new(Vec::<Message>::new());
    let collection = RwSignal::new(None::<String>);
    let question = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let pending_question = RwSignal::new(None::<String>);
    let draft = RwSignal::new(String::new());
    let draft_sources = RwSignal::new(Vec::<Citation>::new());

    let load_conversations = move || {
        spawn_local(async move {
            match api::list_conversations().await {
                Ok(list) => conversations.set(list),
                Err(error) => state.fail(error.to_string()),
            }
        });
    };
    load_conversations();

    let open_conversation = move |conversation: Conversation| {
        active.set(Some(conversation.id.clone()));
        collection.set(conversation.collection_id.clone());
        spawn_local(async move {
            match api::conversation_messages(&conversation.id).await {
                Ok(list) => messages.set(list),
                Err(error) => state.fail(error.to_string()),
            }
        });
    };

    let new_chat = move |_| {
        active.set(None);
        messages.set(Vec::new());
    };

    let delete_conversation = move |id: String| {
        spawn_local(async move {
            match api::delete_conversation(&id).await {
                Ok(()) => {
                    if active.get_untracked().as_deref() == Some(id.as_str()) {
                        active.set(None);
                        messages.set(Vec::new());
                    }
                    load_conversations();
                }
                Err(error) => state.fail(error.to_string()),
            }
        });
    };

    let send = move || {
        let text = question.get_untracked().trim().to_owned();
        if text.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        question.set(String::new());
        pending_question.set(Some(text.clone()));
        draft.set(String::new());
        draft_sources.set(Vec::new());
        let request = AskRequest {
            question: text,
            collection_id: collection.get_untracked(),
            conversation_id: active.get_untracked(),
        };
        spawn_local(async move {
            let result = api::ask(&request, move |event| match event {
                AskEvent::Sources { citations } => draft_sources.set(citations),
                AskEvent::Token { text } => draft.update(|d| d.push_str(&text)),
                AskEvent::Done { .. } => {}
            })
            .await;
            match result {
                Ok(answer) => {
                    active.set(Some(answer.conversation_id.clone()));
                    if let Ok(list) = api::conversation_messages(&answer.conversation_id).await {
                        messages.set(list);
                    }
                    load_conversations();
                }
                Err(error) => {
                    question.set(request.question.clone());
                    state.fail(error.to_string());
                }
            }
            pending_question.set(None);
            draft.set(String::new());
            busy.set(false);
            state.refresh_collections();
        });
    };

    let list_ref = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        messages.track();
        draft.track();
        pending_question.track();
        if let Some(element) = list_ref.get() {
            element.set_scroll_top(element.scroll_height());
        }
    });

    let offline = move || state.runtime.get().is_some_and(|status| !status.reachable);

    view! {
        <div class="ask">
            <aside class="conversations" aria-label=move || i18n.t("ask.history")>
                <button class="primary block" on:click=new_chat>
                    <Svg icon=Icon::Plus />
                    {move || i18n.t("ask.new")}
                </button>
                <h2 class="section-title">{move || i18n.t("ask.history")}</h2>
                <Show
                    when=move || !conversations.get().is_empty()
                    fallback=move || view! { <p class="muted small">{i18n.t("ask.no_history")}</p> }
                >
                    <ul class="conversation-list">
                        <For
                            each=move || conversations.get()
                            key=|c| (c.id.clone(), c.updated_at.clone())
                            children=move |conversation| {
                                let id = conversation.id.clone();
                                let delete_id = conversation.id.clone();
                                let title = conversation.title.clone();
                                view! {
                                    <li class:active=move || active.get().as_deref() == Some(id.as_str())>
                                        <button
                                            class="conversation"
                                            title=title.clone()
                                            on:click=move |_| open_conversation(conversation.clone())
                                        >
                                            {title.clone()}
                                        </button>
                                        <button
                                            class="ghost icon-button"
                                            aria-label=move || i18n.t("common.delete")
                                            on:click=move |_| delete_conversation(delete_id.clone())
                                        >
                                            <Svg icon=Icon::Trash size=14 />
                                        </button>
                                    </li>
                                }
                            }
                        />
                    </ul>
                </Show>
            </aside>

            <section class="chat">
                <header class="chat-header">
                    <h1>{move || i18n.t("ask.title")}</h1>
                    <label class="field inline">
                        <span>{move || i18n.t("ask.search_in")}</span>
                        <select
                            prop:value=move || collection.get().unwrap_or_default()
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                collection.set((!value.is_empty()).then_some(value));
                            }
                        >
                            <option value="">{move || i18n.t("ask.no_collection")}</option>
                            <For
                                each=move || state.collections.get()
                                key=|c| c.id.clone()
                                children=move |c| view! { <option value=c.id.clone()>{c.name.clone()}</option> }
                            />
                        </select>
                    </label>
                </header>

                <Show when=offline>
                    <div class="callout warning">
                        <p>{move || i18n.t("runtime.offline_help")}</p>
                        <button class="secondary" on:click=move |_| state.page.set(Page::Settings)>
                            {move || i18n.t("runtime.open_settings")}
                        </button>
                    </div>
                </Show>

                <div class="messages" node_ref=list_ref aria-live="polite">
                    <Show when=move || messages.get().is_empty() && pending_question.get().is_none()>
                        <div class="empty">
                            <h2>{move || i18n.t("ask.empty_title")}</h2>
                            <p class="muted">{move || i18n.t("ask.empty_body")}</p>
                        </div>
                    </Show>
                    <For
                        each=move || messages.get()
                        key=|m| m.id.clone()
                        children=move |message| view! { <MessageView message /> }
                    />
                    {move || {
                        pending_question
                            .get()
                            .map(|text| {
                                view! {
                                    <article class="message user">
                                        <p class="plain">{text}</p>
                                    </article>
                                    <article class="message assistant" aria-busy="true">
                                        <Show
                                            when=move || !draft.get().is_empty()
                                            fallback=move || view! { <p class="muted typing">{i18n.t("ask.thinking")}</p> }
                                        >
                                            <div class="prose" inner_html=move || markdown::to_html(&draft.get())></div>
                                        </Show>
                                        <Citations citations=draft_sources.get() />
                                    </article>
                                }
                            })
                    }}
                </div>

                <form
                    class="composer"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        send();
                    }
                >
                    <label class="sr-only" for="question">{move || i18n.t("ask.placeholder")}</label>
                    <textarea
                        id="question"
                        rows="2"
                        placeholder=move || i18n.t("ask.placeholder")
                        prop:value=move || question.get()
                        on:input=move |ev| question.set(event_target_value(&ev))
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" && !ev.shift_key() && !ev.is_composing() {
                                ev.prevent_default();
                                send();
                            }
                        }
                    ></textarea>
                    <button
                        type="submit"
                        class="primary"
                        disabled=move || busy.get() || question.get().trim().is_empty()
                    >
                        <Svg icon=Icon::Send />
                        {move || if busy.get() { i18n.t("ask.answering") } else { i18n.t("ask.send") }}
                    </button>
                </form>
            </section>
        </div>
    }
}

#[component]
fn MessageView(message: Message) -> impl IntoView {
    match message.role {
        Role::User => view! {
            <article class="message user">
                <p class="plain">{message.content}</p>
            </article>
        }
        .into_any(),
        _ => view! {
            <article class="message assistant">
                <div class="prose" inner_html=markdown::to_html(&message.content)></div>
                <Citations citations=message.citations />
            </article>
        }
        .into_any(),
    }
}

#[component]
fn Citations(citations: Vec<Citation>) -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();
    let open = RwSignal::new(None::<u32>);
    if citations.is_empty() {
        return ().into_any();
    }
    let details = citations.clone();
    view! {
        <div class="citations">
            <span class="muted small">{move || i18n.t("ask.sources")}</span>
            <div class="chips">
                {citations
                    .into_iter()
                    .map(|c| {
                        let index = c.index;
                        view! {
                            <button
                                class="chip"
                                class:active=move || open.get() == Some(index)
                                aria-expanded=move || (open.get() == Some(index)).to_string()
                                on:click=move |_| {
                                    open.update(|o| *o = if *o == Some(index) { None } else { Some(index) })
                                }
                            >
                                {format!("[{}] {}", c.index, c.title)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            {move || {
                open.get()
                    .and_then(|index| details.iter().find(|c| c.index == index).cloned())
                    .map(|c| {
                        let path = c.path.clone();
                        view! {
                            <div class="citation-detail">
                                <p class="excerpt">{c.excerpt.clone()}</p>
                                <div class="row">
                                    <code class="path" title=c.path.clone()>{c.path.clone()}</code>
                                    <button
                                        class="ghost small"
                                        on:click=move |_| {
                                            let path = path.clone();
                                            spawn_local(async move {
                                                if let Err(error) = api::reveal_path(&path).await {
                                                    state.fail(error.to_string());
                                                }
                                            });
                                        }
                                    >
                                        <Svg icon=Icon::File size=14 />
                                        {move || i18n.t("ask.show_file")}
                                    </button>
                                </div>
                            </div>
                        }
                    })
            }}
        </div>
    }
    .into_any()
}
