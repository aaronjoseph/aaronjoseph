use dioxus::prelude::*;

use crate::AppView;

#[component]
pub fn Navbar(
    view: Signal<AppView>,
    cmd_open: Signal<bool>,
    mut active_blog_slug: Signal<Option<&'static str>>,
    mut active_blog_tag: Signal<Option<&'static str>>,
) -> Element {
    let is_home = view() == AppView::Portfolio;
    let is_blog = view() == AppView::Blog;
    let is_resume = view() == AppView::Resume;

    let mut open_page = move |target: AppView| {
        view.set(target);
        document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
    };

    let mut jump_to_contact = move |_| {
        view.set(AppView::Portfolio);
        document::eval(
            "setTimeout(() => { const el = document.querySelector('#contact'); if (el) el.scrollIntoView({ behavior: 'smooth' }); }, 20);",
        );
    };

    rsx! {
        div { class: "floating-nav-wrap",
            header { class: "floating-nav",
                button {
                    class: if is_home { "fnav-brand is-active" } else { "fnav-brand" },
                    r#type: "button",
                    aria_label: "Aaron Mathew Home",
                    aria_current: if is_home { "page" } else { "false" },
                    onclick: move |_| {
                        view.set(AppView::Portfolio);
                        document::eval("window.scrollTo({ top: 0, behavior: 'smooth' });");
                    },
                    svg {
                        class: "fnav-home-ico",
                        width: "16",
                        height: "16",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        "aria-hidden": "true",
                        path { d: "M3 10.5 L12 3 L21 10.5 V20 a1 1 0 0 1 -1 1 H15 v-6 H9 v6 H4 a1 1 0 0 1 -1 -1 Z" }
                    }
                    span { class: "fnav-brand-text", "Aaron Mathew" }
                    span { class: "fnav-brand-short", "Aaron" }
                }

                span { class: "fnav-sep", "aria-hidden": "true" }

                nav { class: "fnav-links", aria_label: "Pages",
                    button {
                        class: if is_blog { "fnav-link is-active" } else { "fnav-link" },
                        r#type: "button",
                        aria_current: if is_blog { "page" } else { "false" },
                        onclick: move |_| {
                            active_blog_slug.set(None);
                            active_blog_tag.set(None);
                            open_page(AppView::Blog);
                        },
                        "Blog"
                    }
                    button {
                        class: if is_resume { "fnav-link is-active" } else { "fnav-link" },
                        r#type: "button",
                        aria_current: if is_resume { "page" } else { "false" },
                        onclick: move |_| open_page(AppView::Resume),
                        "Résumé"
                    }
                    button {
                        class: "fnav-link fnav-contact",
                        r#type: "button",
                        onclick: move |e| jump_to_contact(e),
                        "Contact"
                    }
                }

                div { class: "fnav-tools",
                    button {
                        class: "fnav-icon-btn",
                        r#type: "button",
                        title: "Quick jump & search (Cmd/Ctrl+K)",
                        aria_label: "Quick jump and search",
                        onclick: move |_| cmd_open.set(true),
                        svg {
                            width: "16",
                            height: "16",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2.1",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            circle { cx: "11", cy: "11", r: "7" }
                            path { d: "M20 20 L16.2 16.2" }
                        }
                    }
                }
            }
        }
    }
}
