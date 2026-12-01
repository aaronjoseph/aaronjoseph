use dioxus::prelude::*;

use crate::{AppView, ThemeMode};

#[component]
pub fn Navbar(view: Signal<AppView>, cmd_open: Signal<bool>, theme: Signal<ThemeMode>) -> Element {
    let mut theme_menu_open = use_signal(|| false);
    let is_home = view() == AppView::Portfolio;
    let is_blog = view() == AppView::Blog;
    let is_resume = view() == AppView::Resume;

    // Close the floating theme popover whenever user clicks outside or presses Escape
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                if (!window.__ajmThemeCloseBound) {
                    window.__ajmThemeCloseBound = true;
                    document.addEventListener('click', (e) => {
                        const pop = document.getElementById('ajm-theme-menu');
                        const btn = document.getElementById('ajm-theme-trigger');
                        if (!pop) return;
                        if (pop.contains(e.target) || (btn && btn.contains(e.target))) return;
                        dioxus.send('close');
                    });
                    window.addEventListener('keydown', (e) => {
                        if (e.key === 'Escape') dioxus.send('close');
                    });
                }
                "#,
            );
            while let Ok(msg) = eval.recv::<String>().await {
                if msg == "close" && theme_menu_open() {
                    theme_menu_open.set(false);
                }
            }
        });
    });

    let mut open_page = move |target: AppView| {
        theme_menu_open.set(false);
        view.set(target);
        document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
    };

    let mut jump_to_contact = move |_| {
        theme_menu_open.set(false);
        view.set(AppView::Portfolio);
        document::eval(
            "setTimeout(() => { const el = document.querySelector('#contact'); if (el) el.scrollIntoView({ behavior: 'smooth' }); }, 20);",
        );
    };

    let cur_theme = theme();

    rsx! {
        div { class: "floating-nav-wrap",
            header { class: "floating-nav",
                button {
                    class: if is_home { "fnav-brand is-active" } else { "fnav-brand" },
                    r#type: "button",
                    aria_label: "Aaron Mathew Home",
                    aria_current: if is_home { "page" } else { "false" },
                    onclick: move |_| {
                        theme_menu_open.set(false);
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
                        onclick: move |_| open_page(AppView::Blog),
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
                        onclick: move |_| {
                            theme_menu_open.set(false);
                            cmd_open.set(true);
                        },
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

                    button {
                        id: "ajm-theme-trigger",
                        class: if theme_menu_open() { "fnav-icon-btn is-open" } else { "fnav-icon-btn" },
                        r#type: "button",
                        title: "Switch color theme",
                        aria_label: "Switch color theme",
                        aria_haspopup: "true",
                        aria_expanded: "{theme_menu_open()}",
                        onclick: move |_| theme_menu_open.toggle(),
                        svg {
                            width: "16",
                            height: "16",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            "aria-hidden": "true",
                            circle { cx: "12", cy: "12", r: "9" }
                            path { d: "M12 3 A9 9 0 0 1 12 21 Z", fill: "currentColor", stroke: "none" }
                        }
                    }
                }

                if theme_menu_open() {
                    div {
                        id: "ajm-theme-menu",
                        class: "theme-popover",
                        role: "radiogroup",
                        aria_label: "Color theme",
                        button {
                            class: if cur_theme == ThemeMode::Light { "theme-opt active" } else { "theme-opt" },
                            r#type: "button",
                            role: "radio",
                            aria_checked: "{cur_theme == ThemeMode::Light}",
                            title: "Switch to Light Theme",
                            aria_label: "Switch to Light Theme",
                            onclick: move |_| {
                                theme.set(ThemeMode::Light);
                                theme_menu_open.set(false);
                            },
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                "aria-hidden": "true",
                                circle { cx: "12", cy: "12", r: "4" }
                                path { d: "M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" }
                            }
                        }
                        button {
                            class: if cur_theme == ThemeMode::Dark { "theme-opt active" } else { "theme-opt" },
                            r#type: "button",
                            role: "radio",
                            aria_checked: "{cur_theme == ThemeMode::Dark}",
                            title: "Switch to Dark Theme",
                            aria_label: "Switch to Dark Theme",
                            onclick: move |_| {
                                theme.set(ThemeMode::Dark);
                                theme_menu_open.set(false);
                            },
                            svg {
                                width: "15",
                                height: "15",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
                            }
                        }
                        button {
                            class: if cur_theme == ThemeMode::Sepia { "theme-opt active" } else { "theme-opt" },
                            r#type: "button",
                            role: "radio",
                            aria_checked: "{cur_theme == ThemeMode::Sepia}",
                            title: "Switch to Warm Paper Theme",
                            aria_label: "Switch to Warm Paper Theme",
                            onclick: move |_| {
                                theme.set(ThemeMode::Sepia);
                                theme_menu_open.set(false);
                            },
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                "aria-hidden": "true",
                                circle { cx: "12", cy: "12", r: "9" }
                                path { d: "M12 3 A9 9 0 0 1 12 21 Z", fill: "currentColor", stroke: "none" }
                            }
                        }
                    }
                }
            }
        }
    }
}
