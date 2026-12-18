//! Workflows: run a team of agents on a request and read each step's work.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::app::use_app;
use crate::format::date_time;
use crate::i18n::use_i18n;
use crate::icons::{Icon, Svg};
use crate::markdown;
use crate::types::{RunRequest, RunStatus, WorkflowDefinition, WorkflowEvent, WorkflowRun};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StepState {
    Waiting,
    Working,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
struct LiveStep {
    role: String,
    goal: String,
    output: String,
    state: StepState,
}

fn steps_for(definition: &WorkflowDefinition) -> Vec<LiveStep> {
    definition
        .steps
        .iter()
        .map(|s| LiveStep {
            role: s.role.clone(),
            goal: s.goal.clone(),
            output: String::new(),
            state: StepState::Waiting,
        })
        .collect()
}

#[component]
pub fn WorkflowsPage() -> impl IntoView {
    let i18n = use_i18n();
    let state = use_app();

    let workflows = RwSignal::new(Vec::<WorkflowDefinition>::new());
    let chosen = RwSignal::new(None::<String>);
    let collection = RwSignal::new(None::<String>);
    let input = RwSignal::new(String::new());
    let running = RwSignal::new(false);
    let steps = RwSignal::new(Vec::<LiveStep>::new());
    let outcome = RwSignal::new(None::<(RunStatus, Option<String>)>);
    let runs = RwSignal::new(Vec::<WorkflowRun>::new());

    let load_runs = move || {
        spawn_local(async move {
            if let Ok(list) = api::list_runs().await {
                runs.set(list);
            }
        });
    };
    spawn_local(async move {
        match api::list_workflows().await {
            Ok(list) => {
                if chosen.get_untracked().is_none() {
                    chosen.set(list.first().map(|w| w.id.clone()));
                }
                workflows.set(list);
            }
            Err(error) => state.fail(error.to_string()),
        }
    });
    load_runs();

    let definition = move || {
        let id = chosen.get()?;
        workflows.get().into_iter().find(|w| w.id == id)
    };

    let run = move || {
        let Some(definition) = definition() else {
            return;
        };
        let text = input.get_untracked().trim().to_owned();
        if text.is_empty() || running.get_untracked() {
            return;
        }
        running.set(true);
        outcome.set(None);
        steps.set(steps_for(&definition));
        let request = RunRequest {
            workflow_id: definition.id.clone(),
            input: text,
            collection_id: collection.get_untracked(),
        };
        spawn_local(async move {
            let result = api::run_workflow(&request, move |event| match event {
                WorkflowEvent::StepStarted { index, .. } => steps.update(|s| {
                    if let Some(step) = s.get_mut(index) {
                        step.state = StepState::Working;
                    }
                }),
                WorkflowEvent::Token { index, text } => steps.update(|s| {
                    if let Some(step) = s.get_mut(index) {
                        step.output.push_str(&text);
                    }
                }),
                WorkflowEvent::StepFinished { index, .. } => steps.update(|s| {
                    if let Some(step) = s.get_mut(index) {
                        step.state = StepState::Done;
                    }
                }),
                WorkflowEvent::RunFinished { status, error, .. } => {
                    outcome.set(Some((status, error)))
                }
                WorkflowEvent::RunStarted { .. } => {}
            })
            .await;
            if let Err(error) = result {
                state.fail(error.to_string());
            }
            running.set(false);
            load_runs();
        });
    };

    let open_run = move |id: String| {
        spawn_local(async move {
            match api::get_run(&id).await {
                Ok(saved) => {
                    chosen.set(Some(saved.workflow_id.clone()));
                    input.set(saved.input.clone());
                    collection.set(saved.collection_id.clone());
                    let base = workflows
                        .get_untracked()
                        .iter()
                        .find(|w| w.id == saved.workflow_id)
                        .map(steps_for)
                        .unwrap_or_default();
                    let mut live = base;
                    for result in &saved.steps {
                        if let Some(step) = live.get_mut(result.index) {
                            step.output = result.output.clone();
                            step.state = StepState::Done;
                        }
                    }
                    steps.set(live);
                    outcome.set(Some((saved.status, saved.error.clone())));
                }
                Err(error) => state.fail(error.to_string()),
            }
        });
    };

    let delete_run = move |id: String| {
        spawn_local(async move {
            match api::delete_run(&id).await {
                Ok(()) => load_runs(),
                Err(error) => state.fail(error.to_string()),
            }
        });
    };

    view! {
        <div class="page">
            <header class="page-header">
                <div>
                    <h1>{move || i18n.t("workflows.title")}</h1>
                    <p class="muted">{move || i18n.t("workflows.subtitle")}</p>
                </div>
            </header>

            <div class="grid" role="radiogroup" aria-label=move || i18n.t("workflows.choose")>
                <For
                    each=move || workflows.get()
                    key=|w| w.id.clone()
                    children=move |workflow| {
                        let id = workflow.id.clone();
                        let select_id = workflow.id.clone();
                        let is_chosen = Signal::derive(move || {
                            chosen.get().as_deref() == Some(id.as_str())
                        });
                        view! {
                            <button
                                class="card workflow-card"
                                role="radio"
                                aria-checked=move || is_chosen.get().to_string()
                                class:active=move || is_chosen.get()
                                on:click=move |_| chosen.set(Some(select_id.clone()))
                            >
                                <strong>{workflow.name.clone()}</strong>
                                <span class="muted small">{workflow.description.clone()}</span>
                                <span class="steps-line">
                                    {workflow
                                        .steps
                                        .iter()
                                        .map(|s| s.role.clone())
                                        .collect::<Vec<_>>()
                                        .join(" → ")}
                                </span>
                            </button>
                        }
                    }
                />
            </div>

            <form
                class="panel run-form"
                on:submit=move |ev| {
                    ev.prevent_default();
                    run();
                }
            >
                <label class="field">
                    <span>{move || i18n.t("workflows.request")}</span>
                    <textarea
                        rows="4"
                        placeholder=move || i18n.t("workflows.placeholder")
                        prop:value=move || input.get()
                        on:input=move |ev| input.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <div class="row space">
                    <label class="field inline">
                        <span>{move || i18n.t("workflows.use_collection")}</span>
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
                    <button
                        type="submit"
                        class="primary"
                        disabled=move || running.get() || input.get().trim().is_empty() || chosen.get().is_none()
                    >
                        <Svg icon=Icon::Workflow />
                        {move || if running.get() { i18n.t("workflows.running") } else { i18n.t("workflows.run") }}
                    </button>
                </div>
            </form>

            {move || {
                outcome
                    .get()
                    .map(|(status, error)| {
                        let failed = status == RunStatus::Failed;
                        view! {
                            <div class="callout" class:warning=failed role="status">
                                {if failed {
                                    i18n.tf("workflows.failed", &[("error", error.unwrap_or_default())])
                                } else {
                                    i18n.t("workflows.completed")
                                }}
                            </div>
                        }
                    })
            }}

            <ol class="steps">
                {move || {
                    steps
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(index, step)| {
                            let state_label = match step.state {
                                StepState::Waiting => i18n.t("workflows.waiting"),
                                StepState::Working => i18n.t("workflows.working"),
                                StepState::Done => i18n.t("workflows.done"),
                            };
                            let class = match step.state {
                                StepState::Waiting => "step waiting",
                                StepState::Working => "step working",
                                StepState::Done => "step done",
                            };
                            view! {
                                <li class=class>
                                    <details open=step.state != StepState::Waiting>
                                        <summary>
                                            <span class="step-number">{index + 1}</span>
                                            <strong>{step.role.clone()}</strong>
                                            <span class="muted">{step.goal.clone()}</span>
                                            <span class="badge">{state_label}</span>
                                        </summary>
                                        <div class="prose" inner_html=markdown::to_html(&step.output)></div>
                                    </details>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ol>

            <section class="panel">
                <header class="panel-header">
                    <h2>{move || i18n.t("workflows.history")}</h2>
                    <button class="ghost" on:click=move |_| load_runs()>
                        <Svg icon=Icon::Refresh size=14 />
                        {move || i18n.t("common.refresh")}
                    </button>
                </header>
                <Show
                    when=move || !runs.get().is_empty()
                    fallback=move || view! { <p class="muted">{i18n.t("workflows.no_history")}</p> }
                >
                    <ul class="run-list">
                        <For
                            each=move || runs.get()
                            key=|r| (r.id.clone(), r.finished_at.clone())
                            children=move |saved| {
                                let open_id = saved.id.clone();
                                let delete_id = saved.id.clone();
                                let status = match saved.status {
                                    RunStatus::Completed => "badge ok",
                                    RunStatus::Failed => "badge error",
                                    RunStatus::Running => "badge",
                                };
                                let status_key = match saved.status {
                                    RunStatus::Completed => "workflows.done",
                                    RunStatus::Failed => "workflows.failed_short",
                                    RunStatus::Running => "workflows.working",
                                };
                                view! {
                                    <li>
                                        <button class="run" on:click=move |_| open_run(open_id.clone())>
                                            <span class=status>{move || i18n.t(status_key)}</span>
                                            <span class="run-input">{saved.input.clone()}</span>
                                            <span class="muted small nowrap">{date_time(&saved.created_at)}</span>
                                        </button>
                                        <button
                                            class="ghost icon-button"
                                            aria-label=move || i18n.t("common.delete")
                                            on:click=move |_| delete_run(delete_id.clone())
                                        >
                                            <Svg icon=Icon::Trash size=14 />
                                        </button>
                                    </li>
                                }
                            }
                        />
                    </ul>
                </Show>
            </section>
        </div>
    }
}
