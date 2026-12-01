use dioxus::prelude::*;

use crate::data::{BLOG_POSTS, DEEP_DIVE_PROJECTS};
use crate::{AppView, ResumeStyle};

#[derive(Clone, Copy)]
enum CmdAction {
    Section(&'static str),
    Project(&'static str),
    Blog,
    BlogPost(&'static str),
    BlogTag(&'static str),
    ResumeStyled,
    ResumeAts,
    CopyEmail,
}

struct CmdItem {
    label: String,
    hint: &'static str,
    keywords: String,
    action: CmdAction,
}

#[component]
pub fn CommandPalette(
    open: Signal<bool>,
    view: Signal<AppView>,
    resume_style: Signal<ResumeStyle>,
    selected_project: Signal<Option<&'static str>>,
    mut active_blog_slug: Signal<Option<&'static str>>,
    mut active_blog_tag: Signal<Option<&'static str>>,
    on_copy_email: EventHandler<()>,
) -> Element {
    let mut query = use_signal(String::new);

    if !open() {
        return rsx! {};
    }

    let mut items = vec![
        CmdItem {
            label: "Open Blog & Notes Page".into(),
            hint: "Page",
            keywords: "blog essays notes articles".into(),
            action: CmdAction::Blog,
        },
        CmdItem {
            label: "Jump to Key Work".into(),
            hint: "#systems",
            keywords: "projects systems work".into(),
            action: CmdAction::Section("#systems"),
        },
        CmdItem {
            label: "Jump to Toolbox".into(),
            hint: "#stack",
            keywords: "skills stack tech".into(),
            action: CmdAction::Section("#stack"),
        },
        CmdItem {
            label: "Jump to The Story So Far".into(),
            hint: "#journey",
            keywords: "career experience roles timeline".into(),
            action: CmdAction::Section("#journey"),
        },
        CmdItem {
            label: "Jump to School & Certifications".into(),
            hint: "#credentials",
            keywords: "education georgia tech certifications".into(),
            action: CmdAction::Section("#credentials"),
        },
        CmdItem {
            label: "Jump to Say Hello".into(),
            hint: "#contact",
            keywords: "contact email linkedin github".into(),
            action: CmdAction::Section("#contact"),
        },
        CmdItem {
            label: "Open Styled Résumé".into(),
            hint: "Styled",
            keywords: "resume cv styled print".into(),
            action: CmdAction::ResumeStyled,
        },
        CmdItem {
            label: "Open Plain / ATS-Compliant Résumé".into(),
            hint: "ATS",
            keywords: "resume cv ats plain text".into(),
            action: CmdAction::ResumeAts,
        },
        CmdItem {
            label: "Copy Email Address".into(),
            hint: "Clipboard",
            keywords: "email copy contact".into(),
            action: CmdAction::CopyEmail,
        },
    ];

    for post in BLOG_POSTS {
        items.push(CmdItem {
            label: format!("Essay: {}", post.title),
            hint: post.date,
            keywords: format!("{} {} {}", post.topic, post.subtitle, post.tags.join(" ")),
            action: CmdAction::BlogPost(post.slug),
        });
    }

    let mut seen_tags: Vec<&'static str> = Vec::new();
    for post in BLOG_POSTS {
        for tag in post.tags {
            if !seen_tags.contains(tag) {
                seen_tags.push(tag);
            }
        }
    }
    for tag in seen_tags {
        items.push(CmdItem {
            label: format!("Filter blog by tag #{tag}"),
            hint: "Blog Tag",
            keywords: format!("tag blog #{tag} {tag}"),
            action: CmdAction::BlogTag(tag),
        });
    }

    for p in DEEP_DIVE_PROJECTS {
        items.push(CmdItem {
            label: format!("Read deep dive: {} ({})", p.title, p.company),
            hint: "Project",
            keywords: format!("{} {}", p.category, p.one_liner),
            action: CmdAction::Project(p.id),
        });
    }

    let q = query().trim().to_lowercase();
    let q_clean = q.strip_prefix('#').unwrap_or(q.as_str());
    let filtered: Vec<CmdItem> = items
        .into_iter()
        .filter(|it| {
            q.is_empty()
                || it.label.to_lowercase().contains(&q)
                || it.label.to_lowercase().contains(q_clean)
                || it.hint.to_lowercase().contains(q_clean)
                || it.keywords.to_lowercase().contains(&q)
                || it.keywords.to_lowercase().contains(q_clean)
        })
        .collect();

    let first_action = filtered.first().map(|it| it.action);

    let mut run_action = move |action: CmdAction| {
        open.set(false);
        query.set(String::new());
        match action {
            CmdAction::Section(sel) => {
                view.set(AppView::Portfolio);
                let js = format!(
                    "setTimeout(() => {{ const el = document.querySelector('{sel}'); if (el) el.scrollIntoView({{ behavior: 'smooth' }}); }}, 20);"
                );
                document::eval(&js);
            }
            CmdAction::Project(pid) => {
                view.set(AppView::Portfolio);
                selected_project.set(Some(pid));
                document::eval(
                    "setTimeout(() => { const el = document.querySelector('#systems'); if (el) el.scrollIntoView({ behavior: 'smooth' }); }, 20);",
                );
            }
            CmdAction::Blog => {
                selected_project.set(None);
                active_blog_slug.set(None);
                active_blog_tag.set(None);
                view.set(AppView::Blog);
                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
            }
            CmdAction::BlogPost(slug) => {
                selected_project.set(None);
                active_blog_tag.set(None);
                active_blog_slug.set(Some(slug));
                view.set(AppView::Blog);
                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
            }
            CmdAction::BlogTag(tag) => {
                selected_project.set(None);
                active_blog_slug.set(None);
                active_blog_tag.set(Some(tag));
                view.set(AppView::Blog);
                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
            }
            CmdAction::ResumeStyled => {
                selected_project.set(None);
                resume_style.set(ResumeStyle::Styled);
                view.set(AppView::Resume);
                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
            }
            CmdAction::ResumeAts => {
                selected_project.set(None);
                resume_style.set(ResumeStyle::Ats);
                view.set(AppView::Resume);
                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
            }
            CmdAction::CopyEmail => on_copy_email.call(()),
        }
    };

    rsx! {
        div {
            class: "cmd-backdrop",
            onclick: move |_| {
                open.set(false);
                query.set(String::new());
            },
            div {
                class: "cmd-dialog",
                role: "dialog",
                aria_modal: "true",
                aria_label: "Quick search",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "cmd-input-wrap",
                    svg {
                        width: "16",
                        height: "16",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        style: "color: var(--text-3);",
                        circle { cx: "11", cy: "11", r: "8" }
                        path { d: "m21 21-4.3-4.3" }
                    }
                    input {
                        class: "cmd-input",
                        r#type: "text",
                        autofocus: true,
                        placeholder: "Search essays, #tags, projects, or sections...",
                        value: "{query}",
                        oninput: move |evt| query.set(evt.value()),
                        onkeydown: move |evt| {
                            if evt.key() == Key::Escape {
                                open.set(false);
                                query.set(String::new());
                            } else if evt.key() == Key::Enter {
                                if let Some(act) = first_action {
                                    run_action(act);
                                }
                            }
                        }
                    }
                    span {
                        style: "font-family: var(--font-mono); font-size: 0.72rem; color: var(--text-3);",
                        "ESC"
                    }
                }

                div { class: "cmd-list",
                    if filtered.is_empty() {
                        div {
                            style: "padding: 14px 12px; color: var(--text-3); font-size: 0.88rem;",
                            "Nothing matching that — try 'Rust', 'ONNX', 'FastAPI', or 'resume'."
                        }
                    } else {
                        for item in filtered {
                            {
                                let act = item.action;
                                let label = item.label.clone();
                                let hint = item.hint;
                                rsx! {
                                    button {
                                        key: "{label}",
                                        class: "cmd-item",
                                        r#type: "button",
                                        onclick: move |_| run_action(act),
                                        span { "{label}" }
                                        span { "{hint}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
