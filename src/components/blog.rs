use dioxus::prelude::*;

use crate::components::systems::{NotebookFieldNotes, RichTitle};
use crate::data::{ArticleBlock, BLOG_POSTS};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BlogLayoutMode {
    Timeline,
    ByTopic,
}

/// Live animated PlanetScale-style SVG comparing `user.age + 1` in Python (Interpreter)
/// vs. Rust (Native Code) using requestAnimationFrame + SVG getPointAtLength() + IntersectionObserver.
#[component]
fn CpuExecutionRaceSketch() -> Element {
    let mut paused = use_signal(|| false);

    use_effect(move || {
        document::eval(
            r#"
            (function() {
                const root = document.getElementById('cpu-race-visual');
                if (!root || root.dataset.bound === '1') return;
                root.dataset.bound = '1';

                const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
                const pyWire = root.querySelector('#py-wire');
                const rsWire = root.querySelector('#rs-wire');
                const pyPkt = root.querySelector('#py-pkt');
                const rsPkt = root.querySelector('#rs-pkt');
                const pyOpsEl = root.querySelector('#py-ops');
                const rsOpsEl = root.querySelector('#rs-ops');
                const pySteps = Array.from(root.querySelectorAll('[data-py-step]'));
                const rsStep = root.querySelector('[data-rs-step]');
                const pyBars = Array.from(root.querySelectorAll('#py-bars rect'));
                const rsBars = Array.from(root.querySelectorAll('#rs-bars rect'));

                if (!pyWire || !rsWire || !pyPkt || !rsPkt) return;

                const pyLen = pyWire.getTotalLength();
                const rsLen = rsWire.getTotalLength();
                const totalBars = pyBars.length;
                const cycleMs = 8800; // Full 20-bar race duration
                const pyOpsPerCycle = 2;
                const rsOpsPerCycle = 19;

                const renderFrame = (progress) => {
                    // Python completes 2 slow loops per cycle
                    const pyTotal = progress * pyOpsPerCycle;
                    const pyLocal = pyTotal % 1;
                    const pyPt = pyWire.getPointAtLength(pyLocal * pyLen);
                    pyPkt.setAttribute('transform', `translate(${pyPt.x.toFixed(1)} ${pyPt.y.toFixed(1)})`);

                    const activeIdx = Math.min(pySteps.length - 1, Math.floor(pyLocal * pySteps.length));
                    pySteps.forEach((el, i) => {
                        el.classList.toggle('is-active', i === activeIdx);
                    });

                    const pyDone = Math.min(pyOpsPerCycle, Math.floor(pyTotal));
                    if (pyOpsEl) pyOpsEl.textContent = String(pyDone);
                    pyBars.forEach((rect, i) => {
                        rect.classList.toggle('is-filled', i < pyDone);
                    });

                    // Rust completes 19 fast loops per cycle
                    const rsTotal = progress * rsOpsPerCycle;
                    const rsLocal = rsTotal % 1;
                    const rsPt = rsWire.getPointAtLength(rsLocal * rsLen);
                    rsPkt.setAttribute('transform', `translate(${rsPt.x.toFixed(1)} ${rsPt.y.toFixed(1)})`);
                    if (rsStep) rsStep.classList.add('is-active');

                    const rsDone = Math.min(rsOpsPerCycle, Math.floor(rsTotal));
                    if (rsOpsEl) rsOpsEl.textContent = String(rsDone);
                    rsBars.forEach((rect, i) => {
                        rect.classList.toggle('is-filled', i < Math.min(totalBars, rsDone));
                    });
                };

                if (reduced) {
                    renderFrame(0.99);
                    return;
                }

                let inView = true;
                let elapsed = 0;
                let lastTs = 0;
                let rafId = 0;

                const step = (ts) => {
                    if (!document.body.contains(root)) return;
                    if (!lastTs) lastTs = ts;
                    const dt = Math.min(64, ts - lastTs);
                    lastTs = ts;

                    const isPaused = root.dataset.paused === '1';
                    if (!isPaused && inView) {
                        elapsed = (elapsed + dt) % (cycleMs + 1100);
                        const progress = Math.min(1, elapsed / cycleMs);
                        renderFrame(progress);
                    }
                    rafId = requestAnimationFrame(step);
                };

                if ('IntersectionObserver' in window) {
                    const io = new IntersectionObserver((entries) => {
                        entries.forEach((e) => { inView = e.isIntersecting; });
                    }, { threshold: 0.1 });
                    io.observe(root);
                }

                renderFrame(0.18);
                rafId = requestAnimationFrame(step);
                void rafId;
            })();
            "#,
        );
    });

    use_effect(move || {
        let p = if paused() { "1" } else { "0" };
        let js = format!(
            "const r = document.getElementById('cpu-race-visual'); if (r) r.dataset.paused = '{p}';"
        );
        document::eval(&js);
    });

    rsx! {
        div { id: "cpu-race-visual", class: "nb-sheet anim-race-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "Live CPU Race · user.age + 1" }
                button {
                    class: "anim-ctrl-btn",
                    r#type: "button",
                    onclick: move |_| paused.toggle(),
                    if paused() { "▶ Play" } else { "❚❚ Pause" }
                }
            }

            div { class: "anim-race-grid",
                // LEFT: Python Interpreter
                div { class: "anim-cpu-card is-py",
                    div { class: "anim-ops-row",
                        div {
                            div { class: "anim-lang", "PYTHON" }
                            div { class: "anim-expr", "user.age + 1" }
                        }
                        div { class: "anim-ops-right",
                            div { id: "py-ops", class: "anim-ops-num", "0" }
                            div { class: "anim-ops-lbl", "OPS" }
                        }
                    }

                    svg {
                        class: "nb-sketch-svg anim-svg",
                        view_box: "0 0 280 220",
                        fill: "none",
                        role: "img",
                        "aria-label": "Python interpreter CPU loop executing five sequential steps per user.age + 1 operation: Find age, Check types, Unwrap, ADD, and Box int",

                        // Outer chip outline + top/bottom pins
                        rect { x: "20", y: "14", width: "240", height: "176", rx: "10", fill: "#faf8f3", stroke: "#32323d", stroke_width: "1.6" }
                        for px in [36, 56, 76, 96, 116, 136, 156, 176, 196, 216, 236] {
                            line { x1: "{px}", y1: "6", x2: "{px}", y2: "14", stroke: "#848292", stroke_width: "1.8" }
                            line { x1: "{px}", y1: "190", x2: "{px}", y2: "198", stroke: "#848292", stroke_width: "1.8" }
                        }
                        for py in [32, 54, 76, 98, 120, 142, 164] {
                            line { x1: "12", y1: "{py}", x2: "20", y2: "{py}", stroke: "#848292", stroke_width: "1.8" }
                            line { x1: "260", y1: "{py}", x2: "268", y2: "{py}", stroke: "#848292", stroke_width: "1.8" }
                        }

                        text { x: "32", y: "31", fill: "#32323d", font_family: "var(--font-mono)", font_size: "10.5", font_weight: "700", "CPU" }
                        text { x: "248", y: "31", text_anchor: "end", fill: "#848292", font_family: "var(--font-mono)", font_size: "9", "INTERPRETER" }

                        // Winding wire connecting the 5 interpreter steps
                        path {
                            id: "py-wire",
                            d: "M 22 52 H 68 M 212 52 H 232 V 81 H 68 M 212 81 H 232 V 110 H 68 M 212 110 H 232 V 139 H 68 M 212 139 H 232 V 168 H 68 M 212 168 H 248 V 188",
                            stroke: "rgba(132, 130, 146, 0.55)",
                            stroke_width: "1.5",
                            stroke_linejoin: "round",
                            fill: "none",
                        }

                        // 5 Interpreter step boxes
                        g { class: "anim-step-box", "data-py-step": "0",
                            rect { x: "68", y: "41", width: "144", height: "22", rx: "5" }
                            text { x: "140", y: "55.5", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "9.8", font_weight: "600", "Find age" }
                        }
                        g { class: "anim-step-box", "data-py-step": "1",
                            rect { x: "68", y: "70", width: "144", height: "22", rx: "5" }
                            text { x: "140", y: "84.5", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "9.8", font_weight: "600", "Check types" }
                        }
                        g { class: "anim-step-box", "data-py-step": "2",
                            rect { x: "68", y: "99", width: "144", height: "22", rx: "5" }
                            text { x: "140", y: "113.5", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "9.8", font_weight: "600", "Unwrap" }
                        }
                        g { class: "anim-step-box", "data-py-step": "3",
                            rect { x: "68", y: "128", width: "144", height: "22", rx: "5" }
                            text { x: "140", y: "142.5", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "9.8", font_weight: "600", "ADD" }
                        }
                        g { class: "anim-step-box", "data-py-step": "4",
                            rect { x: "68", y: "157", width: "144", height: "22", rx: "5" }
                            text { x: "140", y: "171.5", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "9.8", font_weight: "600", "Box int" }
                        }

                        // Animated packet dot
                        g { id: "py-pkt", transform: "translate(22 52)",
                            circle { r: "4.5", fill: "#d97c60" }
                            circle { r: "2", fill: "#ffffff" }
                        }

                        // Bottom 20-cell OPS bar
                        g { id: "py-bars", transform: "translate(20 203)",
                            for i in 0..20 {
                                rect {
                                    key: "pb-{i}",
                                    class: "anim-bar-cell py",
                                    x: "{i * 12}",
                                    y: "0",
                                    width: "10",
                                    height: "10",
                                    rx: "2",
                                }
                            }
                        }
                    }
                }

                // RIGHT: Rust Native Code
                div { class: "anim-cpu-card is-rs",
                    div { class: "anim-ops-row",
                        div {
                            div { class: "anim-lang", "RUST" }
                            div { class: "anim-expr", "user.age + 1" }
                        }
                        div { class: "anim-ops-right",
                            div { id: "rs-ops", class: "anim-ops-num", "0" }
                            div { class: "anim-ops-lbl", "OPS" }
                        }
                    }

                    svg {
                        class: "nb-sketch-svg anim-svg",
                        view_box: "0 0 280 220",
                        fill: "none",
                        role: "img",
                        "aria-label": "Rust native CPU executing a single ADD instruction directly per user.age + 1 operation",

                        rect { x: "20", y: "14", width: "240", height: "176", rx: "10", fill: "#faf8f3", stroke: "#32323d", stroke_width: "1.6" }
                        for px in [36, 56, 76, 96, 116, 136, 156, 176, 196, 216, 236] {
                            line { x1: "{px}", y1: "6", x2: "{px}", y2: "14", stroke: "#848292", stroke_width: "1.8" }
                            line { x1: "{px}", y1: "190", x2: "{px}", y2: "198", stroke: "#848292", stroke_width: "1.8" }
                        }
                        for py in [32, 54, 76, 98, 120, 142, 164] {
                            line { x1: "12", y1: "{py}", x2: "20", y2: "{py}", stroke: "#848292", stroke_width: "1.8" }
                            line { x1: "260", y1: "{py}", x2: "268", y2: "{py}", stroke: "#848292", stroke_width: "1.8" }
                        }

                        text { x: "32", y: "31", fill: "#32323d", font_family: "var(--font-mono)", font_size: "10.5", font_weight: "700", "CPU" }
                        text { x: "248", y: "31", text_anchor: "end", fill: "#848292", font_family: "var(--font-mono)", font_size: "9", "NATIVE CODE" }

                        // Direct fast wire straight through ADD
                        path {
                            id: "rs-wire",
                            d: "M 22 104 H 74 M 206 104 H 246 V 188",
                            stroke: "rgba(63, 124, 102, 0.55)",
                            stroke_width: "1.8",
                            stroke_linejoin: "round",
                            fill: "none",
                        }

                        // Single ADD box
                        g { class: "anim-step-box is-rs is-active", "data-rs-step": "0",
                            rect { x: "74", y: "88", width: "132", height: "32", rx: "6" }
                            text { x: "140", y: "108", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "11.5", font_weight: "700", "ADD" }
                        }

                        // Animated packet dot
                        g { id: "rs-pkt", transform: "translate(22 104)",
                            circle { r: "4.5", fill: "#3f7c66" }
                            circle { r: "2", fill: "#ffffff" }
                        }

                        // Bottom 20-cell OPS bar
                        g { id: "rs-bars", transform: "translate(20 203)",
                            for i in 0..20 {
                                rect {
                                    key: "rb-{i}",
                                    class: "anim-bar-cell rs",
                                    x: "{i * 12}",
                                    y: "0",
                                    width: "10",
                                    height: "10",
                                    rx: "2",
                                }
                            }
                        }
                    }
                }
            }

            div { class: "anim-caption",
                "Illustrative cycle: Python pays lookup, type-check, unbox, and box steps every time; Rust emits a direct native ADD."
            }
        }
    }
}

/// Live animated SVG comparing Python pointer-chasing heap objects vs. Rust contiguous Vec<User>.
#[component]
fn MemoryLayoutRaceSketch() -> Element {
    use_effect(move || {
        document::eval(
            r#"
            (function() {
                const root = document.getElementById('mem-race-visual');
                if (!root || root.dataset.bound === '1') return;
                root.dataset.bound = '1';

                const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
                const pyHops = Array.from(root.querySelectorAll('[data-mem-py]'));
                const rsSlots = Array.from(root.querySelectorAll('[data-mem-rs]'));
                const pyScan = root.querySelector('#mem-py-scan');
                const rsScan = root.querySelector('#mem-rs-scan');

                const pyTargets = [
                    { x: 64, y: 112 },
                    { x: 204, y: 146 },
                    { x: 112, y: 162 },
                    { x: 214, y: 98 },
                ];
                const rsTargets = [
                    { x: 56, y: 118 },
                    { x: 112, y: 118 },
                    { x: 168, y: 118 },
                    { x: 224, y: 118 },
                ];

                const render = (stepIdx) => {
                    pyHops.forEach((el, i) => el.classList.toggle('is-active', i === stepIdx));
                    rsSlots.forEach((el, i) => el.classList.toggle('is-active', i === stepIdx));
                    if (pyScan) {
                        const t = pyTargets[stepIdx];
                        pyScan.setAttribute('transform', `translate(${t.x} ${t.y})`);
                    }
                    if (rsScan) {
                        const t = rsTargets[stepIdx];
                        rsScan.setAttribute('transform', `translate(${t.x} ${t.y})`);
                    }
                };

                render(0);
                if (reduced) return;

                let tick = 0;
                const id = setInterval(() => {
                    if (!document.body.contains(root)) {
                        clearInterval(id);
                        return;
                    }
                    tick = (tick + 1) % 4;
                    render(tick);
                }, 900);
            })();
            "#,
        );
    });

    rsx! {
        div { id: "mem-race-visual", class: "nb-sheet anim-race-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "Memory Layout · Scanning 4 Users" }
            }

            div { class: "anim-race-grid",
                // LEFT: Python List of Heap Pointers
                div { class: "anim-cpu-card is-py",
                    div { class: "anim-mem-head",
                        span { class: "anim-lang", "PYTHON LIST" }
                        span { class: "anim-mem-badge is-miss", "Pointer chasing" }
                    }

                    svg {
                        class: "nb-sketch-svg anim-svg",
                        view_box: "0 0 280 186",
                        fill: "none",
                        role: "img",
                        "aria-label": "Python list storing pointers to scattered PyObject heap boxes across memory",

                        // List array header
                        rect { x: "20", y: "14", width: "240", height: "32", rx: "7", fill: "#faf8f3", stroke: "#32323d", stroke_width: "1.4" }
                        text { x: "30", y: "33", fill: "#848292", font_family: "var(--font-mono)", font_size: "8.2", font_weight: "700", "ptrs:" }
                        rect { x: "66", y: "20", width: "42", height: "20", rx: "4", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1.1" }
                        text { x: "87", y: "33", text_anchor: "middle", fill: "#a95138", font_family: "var(--font-mono)", font_size: "7.5", "0x1a" }
                        rect { x: "114", y: "20", width: "42", height: "20", rx: "4", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1.1" }
                        text { x: "135", y: "33", text_anchor: "middle", fill: "#a95138", font_family: "var(--font-mono)", font_size: "7.5", "0x9f" }
                        rect { x: "162", y: "20", width: "42", height: "20", rx: "4", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1.1" }
                        text { x: "183", y: "33", text_anchor: "middle", fill: "#a95138", font_family: "var(--font-mono)", font_size: "7.5", "0x4c" }
                        rect { x: "210", y: "20", width: "42", height: "20", rx: "4", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1.1" }
                        text { x: "231", y: "33", text_anchor: "middle", fill: "#a95138", font_family: "var(--font-mono)", font_size: "7.5", "0xe2" }

                        // Dashed pointer lines crossing to scattered heap boxes
                        path { d: "M 87 46 C 72 68, 66 76, 64 94", stroke: "#d97c60", stroke_width: "1.2", stroke_dasharray: "3 3" }
                        path { d: "M 135 46 C 148 80, 188 100, 204 128", stroke: "#d97c60", stroke_width: "1.2", stroke_dasharray: "3 3" }
                        path { d: "M 183 46 C 155 82, 128 118, 112 144", stroke: "#d97c60", stroke_width: "1.2", stroke_dasharray: "3 3" }
                        path { d: "M 231 46 C 232 60, 224 68, 214 80", stroke: "#d97c60", stroke_width: "1.2", stroke_dasharray: "3 3" }

                        // Scattered PyObject heap boxes
                        g { class: "anim-step-box", "data-mem-py": "0",
                            rect { x: "24", y: "94", width: "80", height: "34", rx: "7" }
                            text { x: "64", y: "109", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "7.5", font_weight: "700", "PyObject u0" }
                            text { x: "64", y: "121", text_anchor: "middle", fill: "#848292", font_family: "var(--font-mono)", font_size: "6.8", "rc · type · dict" }
                        }
                        g { class: "anim-step-box", "data-mem-py": "1",
                            rect { x: "164", y: "128", width: "80", height: "34", rx: "7" }
                            text { x: "204", y: "143", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "7.5", font_weight: "700", "PyObject u1" }
                            text { x: "204", y: "155", text_anchor: "middle", fill: "#848292", font_family: "var(--font-mono)", font_size: "6.8", "rc · type · dict" }
                        }
                        g { class: "anim-step-box", "data-mem-py": "2",
                            rect { x: "72", y: "144", width: "80", height: "34", rx: "7" }
                            text { x: "112", y: "159", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "7.5", font_weight: "700", "PyObject u2" }
                            text { x: "112", y: "171", text_anchor: "middle", fill: "#848292", font_family: "var(--font-mono)", font_size: "6.8", "rc · type · dict" }
                        }
                        g { class: "anim-step-box", "data-mem-py": "3",
                            rect { x: "174", y: "80", width: "80", height: "34", rx: "7" }
                            text { x: "214", y: "95", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "7.5", font_weight: "700", "PyObject u3" }
                            text { x: "214", y: "107", text_anchor: "middle", fill: "#848292", font_family: "var(--font-mono)", font_size: "6.8", "rc · type · dict" }
                        }

                        circle { id: "mem-py-scan", r: "4", fill: "#d97c60", transform: "translate(64 112)" }
                    }
                }

                // RIGHT: Rust Contiguous Vec<User>
                div { class: "anim-cpu-card is-rs",
                    div { class: "anim-mem-head",
                        span { class: "anim-lang", "RUST Vec<User>" }
                        span { class: "anim-mem-badge is-hit", "1 cache line" }
                    }

                    svg {
                        class: "nb-sketch-svg anim-svg",
                        view_box: "0 0 280 186",
                        fill: "none",
                        role: "img",
                        "aria-label": "Rust Vec<User> storing four contiguous struct values side by side inside one CPU cache line",

                        // Cache line bracket label
                        rect { x: "20", y: "52", width: "240", height: "86", rx: "12", fill: "rgba(225, 237, 231, 0.48)", stroke: "#3f7c66", stroke_width: "1.4", stroke_dasharray: "5 4" }
                        rect { x: "66", y: "42", width: "148", height: "18", rx: "9", fill: "#e1ede7", stroke: "rgba(63, 124, 102, 0.3)" }
                        text { x: "140", y: "54", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "8", font_weight: "700", "SINGLE 64-BYTE CACHE LINE" }

                        // 4 contiguous struct slots
                        g { class: "anim-step-box is-rs", "data-mem-rs": "0",
                            rect { x: "30", y: "74", width: "52", height: "48", rx: "6" }
                            text { x: "56", y: "94", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "8.8", font_weight: "700", "u0" }
                            text { x: "56", y: "109", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "7.3", "age: 29" }
                        }
                        g { class: "anim-step-box is-rs", "data-mem-rs": "1",
                            rect { x: "86", y: "74", width: "52", height: "48", rx: "6" }
                            text { x: "112", y: "94", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "8.8", font_weight: "700", "u1" }
                            text { x: "112", y: "109", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "7.3", "age: 34" }
                        }
                        g { class: "anim-step-box is-rs", "data-mem-rs": "2",
                            rect { x: "142", y: "74", width: "52", height: "48", rx: "6" }
                            text { x: "168", y: "94", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "8.8", font_weight: "700", "u2" }
                            text { x: "168", y: "109", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "7.3", "age: 25" }
                        }
                        g { class: "anim-step-box is-rs", "data-mem-rs": "3",
                            rect { x: "198", y: "74", width: "52", height: "48", rx: "6" }
                            text { x: "224", y: "94", text_anchor: "middle", font_family: "var(--font-mono)", font_size: "8.8", font_weight: "700", "u3" }
                            text { x: "224", y: "109", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "7.3", "age: 41" }
                        }

                        // Sequential scan indicator arrow below
                        path { d: "M 40 156 H 240", stroke: "#3f7c66", stroke_width: "1.8", stroke_linecap: "round" }
                        path { d: "M 234 151 L 242 156 L 234 161", stroke: "#3f7c66", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }
                        text { x: "140", y: "173", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "7.8", font_weight: "700", "zero metadata headers · hardware prefetcher loves this" }

                        circle { id: "mem-rs-scan", r: "4", fill: "#3f7c66", transform: "translate(56 118)" }
                    }
                }
            }

            div { class: "anim-caption",
                "Python hops across scattered heap addresses with per-object headers; Rust scans tightly packed structs sequentially."
            }
        }
    }
}

/// Handcrafted ruled-notebook SVG sketch of the hexagonal Rust monolith & bulkhead pools.
#[component]
fn HexagonalNotebookSketch() -> Element {
    rsx! {
        div { class: "nb-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "Hexagonal Architecture Sketch" }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 296",
                fill: "none",
                role: "img",
                "aria-label": "Notebook sketch showing Incoming Request flowing into Axum HTTP api layer, calling the hexagonal domain core, with four isolated infra bulkhead adapter pools pointing inward",

                // Outer dashed boundary: Single Rust Binary
                rect {
                    x: "8",
                    y: "14",
                    width: "624",
                    height: "248",
                    rx: "18",
                    fill: "rgba(250, 248, 243, 0.72)",
                    stroke: "#848292",
                    stroke_width: "1.4",
                    stroke_dasharray: "6 5",
                }
                rect {
                    x: "24",
                    y: "4",
                    width: "212",
                    height: "20",
                    rx: "10",
                    fill: "#f2e8cd",
                    stroke: "rgba(50, 50, 61, 0.12)",
                }
                text {
                    x: "130",
                    y: "17.5",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-mono)",
                    font_size: "9.2",
                    font_weight: "700",
                    "SINGLE RUST BINARY (IN-PROCESS)"
                }

                // 1. Incoming Request pill
                rect {
                    x: "24",
                    y: "108",
                    width: "96",
                    height: "54",
                    rx: "14",
                    fill: "#f3e7e1",
                    stroke: "#d97c60",
                    stroke_width: "1.6",
                }
                text {
                    x: "72",
                    y: "131",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11.5",
                    font_weight: "700",
                    "Incoming"
                }
                text {
                    x: "72",
                    y: "147",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "10",
                    font_weight: "600",
                    "Request"
                }

                // Arrow: Request -> api
                path {
                    d: "M 120 135 C 132 134, 136 136, 146 135",
                    stroke: "#d97c60",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 141 130 L 148 135 L 141 140",
                    stroke: "#d97c60",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                // 2. API Layer box
                rect {
                    x: "150",
                    y: "86",
                    width: "118",
                    height: "98",
                    rx: "15",
                    fill: "#faf8f3",
                    stroke: "#32323d",
                    stroke_width: "1.6",
                }
                rect { x: "162", y: "96", width: "44", height: "18", rx: "9", fill: "#f3e3db" }
                text {
                    x: "184",
                    y: "108",
                    text_anchor: "middle",
                    fill: "#b44a2f",
                    font_family: "var(--font-mono)",
                    font_size: "9.5",
                    font_weight: "700",
                    "api"
                }
                text {
                    x: "162",
                    y: "132",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "12",
                    font_weight: "700",
                    "Axum HTTP"
                }
                text { x: "162", y: "150", fill: "#5e5d6b", font_family: "var(--font-sans)", font_size: "10", "• Validate DTOs" }
                text { x: "162", y: "165", fill: "#5e5d6b", font_family: "var(--font-sans)", font_size: "10", "• Map response" }

                // Arrow: api -> domain
                path {
                    d: "M 268 135 C 282 134, 288 136, 302 135",
                    stroke: "#3f7c66",
                    stroke_width: "2.1",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 296 130 L 303 135 L 296 140",
                    stroke: "#3f7c66",
                    stroke_width: "2.1",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
                text {
                    x: "285",
                    y: "125",
                    text_anchor: "middle",
                    fill: "#3f7c66",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    font_weight: "700",
                    "calls"
                }

                // 3. DOMAIN Core Hexagon
                polygon {
                    points: "324,58 430,58 454,135 430,212 324,212 304,135",
                    fill: "#e1ede7",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                }
                rect {
                    x: "344",
                    y: "72",
                    width: "66",
                    height: "19",
                    rx: "9.5",
                    fill: "#faf8f3",
                    stroke: "rgba(63, 124, 102, 0.35)",
                }
                text {
                    x: "377",
                    y: "84.5",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "9.5",
                    font_weight: "700",
                    "domain"
                }
                text {
                    x: "377",
                    y: "111",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "12",
                    font_weight: "700",
                    "Search & Rank"
                }
                text {
                    x: "377",
                    y: "127",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11.5",
                    font_weight: "700",
                    "Orchestration"
                }
                line {
                    x1: "330",
                    y1: "140",
                    x2: "424",
                    y2: "140",
                    stroke: "rgba(63, 124, 102, 0.3)",
                    stroke_dasharray: "3 3",
                }
                text {
                    x: "377",
                    y: "158",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "9",
                    font_weight: "600",
                    "Ports & Traits"
                }
                text { x: "377", y: "174", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-sans)", font_size: "9.5", "Typed structs only" }
                text { x: "377", y: "189", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-sans)", font_size: "9.5", "Zero infra imports" }

                // Inward dashed arrows: infra -> domain
                path { d: "M 488 56 C 472 58, 464 78, 449 98", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 455 97 L 448 99 L 449 92", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                path { d: "M 488 108 C 474 110, 466 118, 455 126", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 462 126 L 454 127 L 457 120", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                path { d: "M 488 162 C 474 160, 466 152, 455 144", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 457 150 L 454 143 L 462 144", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                path { d: "M 488 214 C 472 212, 464 192, 449 172", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 449 179 L 448 171 L 455 173", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                // 4. INFRA Bulkhead Pools
                rect { x: "490", y: "32", width: "126", height: "44", rx: "11", fill: "#eae6f2", stroke: "#7b7296", stroke_width: "1.4" }
                text { x: "553", y: "51", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Recall Fan-Out" }
                text { x: "553", y: "66", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Order-preserving" }

                rect { x: "490", y: "85", width: "126", height: "44", rx: "11", fill: "#f2e8cd", stroke: "#b99c55", stroke_width: "1.4" }
                text { x: "553", y: "104", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Metadata Pool" }
                text { x: "553", y: "119", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Bulk HMGET lane" }

                rect { x: "490", y: "138", width: "126", height: "44", rx: "11", fill: "#e1ede7", stroke: "#3f7c66", stroke_width: "1.4" }
                text { x: "553", y: "157", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "LTR + ONNX Pool" }
                text { x: "553", y: "172", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "spawn_blocking" }

                rect { x: "490", y: "191", width: "126", height: "44", rx: "11", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1.4" }
                text { x: "553", y: "210", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "ESCI Cache Pool" }
                text { x: "553", y: "225", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Async write-back" }

                text {
                    x: "553",
                    y: "252",
                    text_anchor: "middle",
                    fill: "#7b7296",
                    font_family: "var(--font-mono)",
                    font_size: "8.6",
                    font_weight: "700",
                    "infra · domain::ports"
                }

                // Bottom handwritten-style margin caption
                text {
                    x: "320",
                    y: "284",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-serif)",
                    font_style: "italic",
                    font_size: "11.5",
                    "Dependencies point strictly inward (api → domain ← infra) · Distinct OpenTelemetry spans per stage"
                }
            }
        }
    }
}

/// Handcrafted ruled-notebook SVG sketch comparing the two hexagonal Rust layouts:
/// Single-Crate Layout (src/) vs. Cargo Workspace Layout (crates/).
#[component]
fn WorkspaceLayoutNotebookSketch() -> Element {
    rsx! {
        div { class: "nb-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "Single-Crate vs. Workspace Layout" }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 318",
                fill: "none",
                role: "img",
                "aria-label": "Notebook sketch comparing the two hexagonal Rust project structures: a Single-Crate layout with modules inside src/ versus a Cargo Workspace layout with separate crates under crates/ for domain, infra, api, and shared",

                // Left Card: Single-Crate Layout
                rect {
                    x: "10",
                    y: "18",
                    width: "286",
                    height: "260",
                    rx: "16",
                    fill: "rgba(242, 232, 205, 0.36)",
                    stroke: "#b99c55",
                    stroke_width: "1.4",
                    stroke_dasharray: "6 4",
                }
                rect {
                    x: "24",
                    y: "8",
                    width: "148",
                    height: "20",
                    rx: "10",
                    fill: "#f2e8cd",
                    stroke: "rgba(185, 156, 85, 0.4)",
                }
                text {
                    x: "98",
                    y: "21.5",
                    text_anchor: "middle",
                    fill: "#7c6222",
                    font_family: "var(--font-mono)",
                    font_size: "8.6",
                    font_weight: "700",
                    "1. SINGLE-CRATE LAYOUT"
                }

                text {
                    x: "26",
                    y: "46",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11.5",
                    font_weight: "700",
                    "Small-to-medium projects"
                }
                text {
                    x: "26",
                    y: "61",
                    fill: "#5e5d6b",
                    font_family: "var(--font-sans)",
                    font_size: "9.5",
                    "One Cargo.toml · modules inside src/"
                }

                // Left tree container
                rect {
                    x: "24",
                    y: "72",
                    width: "258",
                    height: "154",
                    rx: "12",
                    fill: "#faf8f3",
                    stroke: "rgba(50, 50, 61, 0.14)",
                    stroke_width: "1.2",
                }
                text { x: "38", y: "92", fill: "#32323d", font_family: "var(--font-mono)", font_size: "9.3", font_weight: "700", "my-app/" }
                text { x: "38", y: "108", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.8", "├── Cargo.toml" }
                text { x: "38", y: "124", fill: "#32323d", font_family: "var(--font-mono)", font_size: "8.8", font_weight: "700", "└── src/" }
                text { x: "54", y: "140", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.7", "├── main.rs · lib.rs" }
                text { x: "54", y: "157", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "├── domain/" }
                text { x: "142", y: "157", fill: "#848292", font_family: "var(--font-mono)", font_size: "8", "models, ports" }
                text { x: "54", y: "174", fill: "#5b5276", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "├── infra/" }
                text { x: "142", y: "174", fill: "#848292", font_family: "var(--font-mono)", font_size: "8", "db, redis, http" }
                text { x: "54", y: "191", fill: "#a95138", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "└── api/" }
                text { x: "142", y: "191", fill: "#848292", font_family: "var(--font-mono)", font_size: "8", "routes, dtos" }
                line {
                    x1: "38",
                    y1: "204",
                    x2: "268",
                    y2: "204",
                    stroke: "rgba(50, 50, 61, 0.09)",
                    stroke_dasharray: "3 3",
                }
                text {
                    x: "153",
                    y: "218",
                    text_anchor: "middle",
                    fill: "#7c6222",
                    font_family: "var(--font-mono)",
                    font_size: "8.1",
                    "1 compilation unit → rebuilds whole crate"
                }

                // Left footer pill
                rect { x: "24", y: "236", width: "258", height: "28", rx: "9", fill: "#f2e8cd" }
                text {
                    x: "153",
                    y: "253.5",
                    text_anchor: "middle",
                    fill: "#7c6222",
                    font_family: "var(--font-mono)",
                    font_size: "8.2",
                    font_weight: "700",
                    "Boundaries by convention & code review"
                }

                // Middle VS badge
                circle {
                    cx: "314",
                    cy: "148",
                    r: "14",
                    fill: "#faf8f3",
                    stroke: "#3f7c66",
                    stroke_width: "1.4",
                }
                text {
                    x: "314",
                    y: "151.5",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    font_weight: "700",
                    "VS"
                }

                // Right Card: Cargo Workspace Layout (Our Choice)
                rect {
                    x: "332",
                    y: "18",
                    width: "296",
                    height: "260",
                    rx: "16",
                    fill: "rgba(225, 237, 231, 0.46)",
                    stroke: "#3f7c66",
                    stroke_width: "1.7",
                }
                rect {
                    x: "346",
                    y: "8",
                    width: "156",
                    height: "20",
                    rx: "10",
                    fill: "#e1ede7",
                    stroke: "rgba(63, 124, 102, 0.35)",
                }
                text {
                    x: "424",
                    y: "21.5",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.6",
                    font_weight: "700",
                    "2. WORKSPACE LAYOUT"
                }

                rect { x: "522", y: "8", width: "92", height: "20", rx: "10", fill: "#3f7c66" }
                text {
                    x: "568",
                    y: "21.5",
                    text_anchor: "middle",
                    fill: "#faf8f3",
                    font_family: "var(--font-mono)",
                    font_size: "8.1",
                    font_weight: "700",
                    "OUR CHOICE ✓"
                }

                text {
                    x: "348",
                    y: "46",
                    fill: "#2c6350",
                    font_family: "var(--font-display)",
                    font_size: "11.5",
                    font_weight: "700",
                    "Large-scale multi-crate workspace"
                }
                text {
                    x: "348",
                    y: "61",
                    fill: "#5e5d6b",
                    font_family: "var(--font-sans)",
                    font_size: "9.5",
                    "Separate crates under crates/ · shared deps"
                }

                // Right tree container
                rect {
                    x: "346",
                    y: "72",
                    width: "268",
                    height: "154",
                    rx: "12",
                    fill: "#faf8f3",
                    stroke: "#3f7c66",
                    stroke_width: "1.3",
                }
                text { x: "360", y: "92", fill: "#32323d", font_family: "var(--font-mono)", font_size: "9.3", font_weight: "700", "my-app/" }
                text { x: "360", y: "108", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.8", "├── Cargo.toml" }
                text { x: "466", y: "108", fill: "#3f7c66", font_family: "var(--font-mono)", font_size: "8.1", "[workspace]" }
                text { x: "360", y: "124", fill: "#32323d", font_family: "var(--font-mono)", font_size: "8.8", font_weight: "700", "└── crates/" }
                text { x: "376", y: "141", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "├── domain/" }
                text { x: "466", y: "141", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8", "zero axum/db deps" }
                text { x: "376", y: "158", fill: "#5b5276", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "├── infra/" }
                text { x: "466", y: "158", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8", "deps: domain, SDKs" }
                text { x: "376", y: "175", fill: "#a95138", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "├── api/" }
                text { x: "466", y: "175", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8", "deps: domain, axum" }
                text { x: "376", y: "192", fill: "#7c6222", font_family: "var(--font-mono)", font_size: "8.7", font_weight: "700", "└── shared/" }
                text { x: "466", y: "192", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8", "config, telemetry" }
                line {
                    x1: "360",
                    y1: "204",
                    x2: "600",
                    y2: "204",
                    stroke: "rgba(63, 124, 102, 0.22)",
                    stroke_dasharray: "3 3",
                }
                text {
                    x: "480",
                    y: "218",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.1",
                    font_weight: "700",
                    "Cached per crate → faster LLVM rebuilds"
                }

                // Right footer pill
                rect { x: "346", y: "236", width: "268", height: "28", rx: "9", fill: "#e1ede7" }
                text {
                    x: "480",
                    y: "253.5",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.2",
                    font_weight: "700",
                    "Cargo enforces api → domain ← infra"
                }

                // Bottom caption
                text {
                    x: "320",
                    y: "304",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-serif)",
                    font_style: "italic",
                    font_size: "11.2",
                    "Adapted from Bulletproof Rust Web · Start single-crate for small apps; split into workspace crates at scale"
                }
            }
        }
    }
}

/// Handcrafted ruled-notebook SVG sketch of GPU reranker async write-back caching.
#[component]
fn AsyncCacheNotebookSketch() -> Element {
    rsx! {
        div { class: "nb-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "Async Write-Back Cache Sketch" }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 296",
                fill: "none",
                role: "img",
                "aria-label": "Notebook sketch showing an early cache read overlapping recall, XXH3 hash freshness check routing hits directly to ordered response and misses to the GPU reranker, and a bounded async background batch queue with a memory watermark gate flushing to Redis",

                // Top Fast Response Lane
                rect {
                    x: "12",
                    y: "14",
                    width: "616",
                    height: "128",
                    rx: "16",
                    fill: "rgba(225, 237, 231, 0.45)",
                    stroke: "#3f7c66",
                    stroke_width: "1.4",
                    stroke_dasharray: "6 4",
                }
                rect {
                    x: "26",
                    y: "4",
                    width: "218",
                    height: "20",
                    rx: "10",
                    fill: "#e1ede7",
                    stroke: "rgba(63, 124, 102, 0.3)",
                }
                text {
                    x: "135",
                    y: "17.5",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "9",
                    font_weight: "700",
                    "CRITICAL PATH · FAST RESPONSE"
                }

                // Box 1: Early Cache Read
                rect {
                    x: "26",
                    y: "40",
                    width: "114",
                    height: "78",
                    rx: "13",
                    fill: "#faf8f3",
                    stroke: "#32323d",
                    stroke_width: "1.5",
                }
                text {
                    x: "83",
                    y: "64",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Early Cache"
                }
                text {
                    x: "83",
                    y: "80",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Read"
                }
                text {
                    x: "83",
                    y: "100",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    "Overlaps recall"
                }

                // Arrow 1 -> 2
                path {
                    d: "M 140 79 H 164",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 159 74 L 166 79 L 159 84",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                // Box 2: Hash Freshness Check
                rect {
                    x: "168",
                    y: "40",
                    width: "122",
                    height: "78",
                    rx: "13",
                    fill: "#f2e8cd",
                    stroke: "#b99c55",
                    stroke_width: "1.5",
                }
                text {
                    x: "229",
                    y: "64",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Hash Freshness"
                }
                text {
                    x: "229",
                    y: "80",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Check"
                }
                text {
                    x: "229",
                    y: "100",
                    text_anchor: "middle",
                    fill: "#7c6222",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    "Override → XXH3"
                }

                // Hit bypass curved path
                path {
                    d: "M 290 58 C 343 32, 433 32, 494 58",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 487 52 L 495 58 L 487 62",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
                rect { x: "340", y: "28", width: "104", height: "18", rx: "9", fill: "#e1ede7" }
                text {
                    x: "392",
                    y: "40",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    font_weight: "700",
                    "HITS BYPASS GPU"
                }

                // Misses arrow -> GPU Reranker
                path {
                    d: "M 290 93 H 326",
                    stroke: "#d97c60",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 321 88 L 328 93 L 321 98",
                    stroke: "#d97c60",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
                text {
                    x: "308",
                    y: "85",
                    text_anchor: "middle",
                    fill: "#b44a2f",
                    font_family: "var(--font-mono)",
                    font_size: "8",
                    font_weight: "700",
                    "miss"
                }

                // Box 3: GPU Reranker
                rect {
                    x: "330",
                    y: "62",
                    width: "128",
                    height: "62",
                    rx: "13",
                    fill: "#f3e7e1",
                    stroke: "#d97c60",
                    stroke_width: "1.6",
                }
                text {
                    x: "394",
                    y: "86",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "GPU Reranker"
                }
                text {
                    x: "394",
                    y: "104",
                    text_anchor: "middle",
                    fill: "#a95138",
                    font_family: "var(--font-mono)",
                    font_size: "8.3",
                    "Misses only · lean logs"
                }

                // Arrow GPU -> Ordered Response
                path {
                    d: "M 458 93 H 494",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 489 88 L 496 93 L 489 98",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                // Box 4: Ordered Response
                rect {
                    x: "498",
                    y: "42",
                    width: "114",
                    height: "76",
                    rx: "13",
                    fill: "#e1ede7",
                    stroke: "#3f7c66",
                    stroke_width: "1.8",
                }
                text {
                    x: "555",
                    y: "70",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Ordered"
                }
                text {
                    x: "555",
                    y: "86",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Response"
                }
                text {
                    x: "555",
                    y: "104",
                    text_anchor: "middle",
                    fill: "#3f7c66",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    "Zero write wait"
                }

                // Fire-and-forget dashed arrow down to Background Writer
                path {
                    d: "M 394 124 V 166",
                    stroke: "#7b7296",
                    stroke_width: "2",
                    stroke_dasharray: "4 3",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 389 160 L 394 168 L 399 160",
                    stroke: "#7b7296",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
                rect { x: "402", y: "138", width: "114", height: "18", rx: "9", fill: "#eae6f2" }
                text {
                    x: "459",
                    y: "150",
                    text_anchor: "middle",
                    fill: "#5b5276",
                    font_family: "var(--font-mono)",
                    font_size: "8.2",
                    font_weight: "700",
                    "async fire & forget"
                }

                // Bottom Background Lane
                rect {
                    x: "12",
                    y: "170",
                    width: "616",
                    height: "84",
                    rx: "16",
                    fill: "rgba(234, 230, 242, 0.45)",
                    stroke: "#7b7296",
                    stroke_width: "1.4",
                    stroke_dasharray: "6 4",
                }
                rect {
                    x: "26",
                    y: "160",
                    width: "232",
                    height: "20",
                    rx: "10",
                    fill: "#eae6f2",
                    stroke: "rgba(123, 114, 150, 0.3)",
                }
                text {
                    x: "142",
                    y: "173.5",
                    text_anchor: "middle",
                    fill: "#5b5276",
                    font_family: "var(--font-mono)",
                    font_size: "9",
                    font_weight: "700",
                    "BACKGROUND · ASYNC WRITE-BACK"
                }

                rect {
                    x: "32",
                    y: "190",
                    width: "164",
                    height: "48",
                    rx: "11",
                    fill: "#faf8f3",
                    stroke: "#7b7296",
                    stroke_width: "1.4",
                }
                text {
                    x: "114",
                    y: "211",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "10.5",
                    font_weight: "700",
                    "Bounded Batch Queue"
                }
                text {
                    x: "114",
                    y: "227",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "8.3",
                    "Coalesced pipelined writes"
                }

                path {
                    d: "M 196 214 H 230",
                    stroke: "#7b7296",
                    stroke_width: "1.8",
                    stroke_dasharray: "4 3",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 225 209 L 232 214 L 225 219",
                    stroke: "#7b7296",
                    stroke_width: "1.8",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                rect {
                    x: "234",
                    y: "190",
                    width: "174",
                    height: "48",
                    rx: "11",
                    fill: "#f2e8cd",
                    stroke: "#b99c55",
                    stroke_width: "1.4",
                }
                text {
                    x: "321",
                    y: "211",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "10.5",
                    font_weight: "700",
                    "Memory Watermark Gate"
                }
                text {
                    x: "321",
                    y: "227",
                    text_anchor: "middle",
                    fill: "#7c6222",
                    font_family: "var(--font-mono)",
                    font_size: "8.3",
                    "Pauses under pressure"
                }

                path {
                    d: "M 408 214 H 442",
                    stroke: "#7b7296",
                    stroke_width: "1.8",
                    stroke_dasharray: "4 3",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 437 209 L 444 214 L 437 219",
                    stroke: "#7b7296",
                    stroke_width: "1.8",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                rect {
                    x: "446",
                    y: "190",
                    width: "164",
                    height: "48",
                    rx: "11",
                    fill: "#faf8f3",
                    stroke: "#3f7c66",
                    stroke_width: "1.4",
                }
                text {
                    x: "528",
                    y: "211",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "10.5",
                    font_weight: "700",
                    "Redis Cache Store"
                }
                text {
                    x: "528",
                    y: "227",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.3",
                    "HSET + jittered EXPIRE NX"
                }

                // Bottom caption
                text {
                    x: "320",
                    y: "282",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-serif)",
                    font_style: "italic",
                    font_size: "11.5",
                    "Cache failures fail open to the model · Background writes never block or fail a live request"
                }
            }
        }
    }
}

/// Handcrafted ruled-notebook SVG sketch of ONNX Runtime session pooling & non-blocking Tokio scheduling.
#[component]
fn OnnxPoolNotebookSketch() -> Element {
    rsx! {
        div { class: "nb-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "ONNX Session Pool Sketch" }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 296",
                fill: "none",
                role: "img",
                "aria-label": "Notebook sketch separating Tokio async I/O workers assembling flat Vec<f32> features and acquiring an admission semaphore from a dedicated CPU blocking pool of single-threaded ONNX Runtime sessions with per-request A/B branch routing",

                // Left Zone: Async I/O Workers (Tokio)
                rect {
                    x: "12",
                    y: "18",
                    width: "234",
                    height: "236",
                    rx: "16",
                    fill: "rgba(225, 237, 231, 0.42)",
                    stroke: "#3f7c66",
                    stroke_width: "1.4",
                    stroke_dasharray: "6 4",
                }
                rect {
                    x: "26",
                    y: "8",
                    width: "174",
                    height: "20",
                    rx: "10",
                    fill: "#e1ede7",
                    stroke: "rgba(63, 124, 102, 0.3)",
                }
                text {
                    x: "113",
                    y: "21.5",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "9",
                    font_weight: "700",
                    "ASYNC I/O WORKERS (TOKIO)"
                }

                rect {
                    x: "30",
                    y: "46",
                    width: "198",
                    height: "58",
                    rx: "12",
                    fill: "#faf8f3",
                    stroke: "#32323d",
                    stroke_width: "1.5",
                }
                text {
                    x: "129",
                    y: "69",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Feature Assembly"
                }
                text {
                    x: "129",
                    y: "88",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    "Flat Vec<f32> · zero DataFrames"
                }

                path {
                    d: "M 129 104 V 130",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 124 125 L 129 132 L 134 125",
                    stroke: "#3f7c66",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }

                rect {
                    x: "30",
                    y: "134",
                    width: "198",
                    height: "56",
                    rx: "12",
                    fill: "#f2e8cd",
                    stroke: "#b99c55",
                    stroke_width: "1.5",
                }
                text {
                    x: "129",
                    y: "157",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Admission Semaphore"
                }
                text {
                    x: "129",
                    y: "175",
                    text_anchor: "middle",
                    fill: "#7c6222",
                    font_family: "var(--font-mono)",
                    font_size: "8.5",
                    "Bounded permits · fair queueing"
                }

                text {
                    x: "129",
                    y: "218",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-mono)",
                    font_size: "8.3",
                    font_weight: "700",
                    "Network & Redis I/O stay unblocked"
                }
                text {
                    x: "129",
                    y: "234",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-sans)",
                    font_size: "9.5",
                    "No Mutex<Session> on async threads"
                }

                // Bridge arrow: spawn_blocking
                path {
                    d: "M 228 162 H 316",
                    stroke: "#d97c60",
                    stroke_width: "2.2",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 310 157 L 318 162 L 310 167",
                    stroke: "#d97c60",
                    stroke_width: "2.2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
                rect {
                    x: "236",
                    y: "136",
                    width: "90",
                    height: "20",
                    rx: "10",
                    fill: "#f3e7e1",
                    stroke: "#d97c60",
                    stroke_width: "1",
                }
                text {
                    x: "281",
                    y: "149",
                    text_anchor: "middle",
                    fill: "#a95138",
                    font_family: "var(--font-mono)",
                    font_size: "8.2",
                    font_weight: "700",
                    "spawn_blocking"
                }

                // Right Zone: Dedicated CPU Pool · ONNX Runtime
                rect {
                    x: "322",
                    y: "18",
                    width: "306",
                    height: "236",
                    rx: "16",
                    fill: "rgba(234, 230, 242, 0.42)",
                    stroke: "#7b7296",
                    stroke_width: "1.4",
                    stroke_dasharray: "6 4",
                }
                rect {
                    x: "336",
                    y: "8",
                    width: "244",
                    height: "20",
                    rx: "10",
                    fill: "#eae6f2",
                    stroke: "rgba(123, 114, 150, 0.3)",
                }
                text {
                    x: "458",
                    y: "21.5",
                    text_anchor: "middle",
                    fill: "#5b5276",
                    font_family: "var(--font-mono)",
                    font_size: "9",
                    font_weight: "700",
                    "DEDICATED CPU POOL · ONNX RUNTIME"
                }

                // Branch selector bar (generous side padding)
                rect {
                    x: "336",
                    y: "40",
                    width: "278",
                    height: "28",
                    rx: "10",
                    fill: "#faf8f3",
                    stroke: "rgba(50, 50, 61, 0.12)",
                }
                text {
                    x: "475",
                    y: "57.5",
                    text_anchor: "middle",
                    fill: "#5b5276",
                    font_family: "var(--font-mono)",
                    font_size: "8.2",
                    font_weight: "700",
                    "A/B Branch Selector · [Model A | Model B]"
                }

                // 3 Pooled ONNX Sessions
                rect {
                    x: "340",
                    y: "82",
                    width: "128",
                    height: "44",
                    rx: "11",
                    fill: "#faf8f3",
                    stroke: "#7b7296",
                    stroke_width: "1.4",
                }
                text {
                    x: "404",
                    y: "101",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "10.5",
                    font_weight: "700",
                    "ONNX Session #1"
                }
                text {
                    x: "404",
                    y: "116",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "8.1",
                    "1 intra · 1 inter thread"
                }

                rect {
                    x: "340",
                    y: "136",
                    width: "128",
                    height: "44",
                    rx: "11",
                    fill: "#faf8f3",
                    stroke: "#7b7296",
                    stroke_width: "1.4",
                }
                text {
                    x: "404",
                    y: "155",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "10.5",
                    font_weight: "700",
                    "ONNX Session #2"
                }
                text {
                    x: "404",
                    y: "170",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "8.1",
                    "1 intra · 1 inter thread"
                }

                rect {
                    x: "340",
                    y: "190",
                    width: "128",
                    height: "44",
                    rx: "11",
                    fill: "#faf8f3",
                    stroke: "#7b7296",
                    stroke_width: "1.4",
                }
                text {
                    x: "404",
                    y: "209",
                    text_anchor: "middle",
                    fill: "#32323d",
                    font_family: "var(--font-display)",
                    font_size: "10.5",
                    font_weight: "700",
                    "ONNX Session #N"
                }
                text {
                    x: "404",
                    y: "224",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-mono)",
                    font_size: "8.1",
                    "Sized to CPU cores"
                }

                // Curves converging into Ranked Scores
                path {
                    d: "M 468 104 C 482 106, 488 128, 502 144",
                    stroke: "#3f7c66",
                    stroke_width: "1.7",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 468 158 H 502",
                    stroke: "#3f7c66",
                    stroke_width: "1.7",
                    stroke_linecap: "round",
                }
                path {
                    d: "M 468 212 C 482 210, 488 188, 502 172",
                    stroke: "#3f7c66",
                    stroke_width: "1.7",
                    stroke_linecap: "round",
                }

                rect {
                    x: "504",
                    y: "122",
                    width: "108",
                    height: "72",
                    rx: "13",
                    fill: "#e1ede7",
                    stroke: "#3f7c66",
                    stroke_width: "1.8",
                }
                text {
                    x: "558",
                    y: "150",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Ranked"
                }
                text {
                    x: "558",
                    y: "166",
                    text_anchor: "middle",
                    fill: "#2c6350",
                    font_family: "var(--font-display)",
                    font_size: "11",
                    font_weight: "700",
                    "Scores"
                }
                text {
                    x: "558",
                    y: "183",
                    text_anchor: "middle",
                    fill: "#3f7c66",
                    font_family: "var(--font-mono)",
                    font_size: "8.2",
                    "Predictable tail"
                }

                // Bottom caption
                text {
                    x: "320",
                    y: "282",
                    text_anchor: "middle",
                    fill: "#5e5d6b",
                    font_family: "var(--font-serif)",
                    font_style: "italic",
                    font_size: "11.5",
                    "Clean separation of feature assembly, concurrency admission, and CPU-pinned ONNX execution"
                }
            }
        }
    }
}

/// Inline prose segments parsed from lightweight markdown (`code` and `[label](url)`).
enum InlineSeg<'a> {
    Text(&'a str),
    Code(&'a str),
    Link(&'a str, &'a str),
}

fn parse_inline(mut input: &str) -> Vec<InlineSeg<'_>> {
    let mut out = Vec::new();
    while !input.is_empty() {
        let next_tick = input.find('`');
        let next_brack = input.find('[');

        let next_pos = match (next_tick, next_brack) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        };

        let Some(pos) = next_pos else {
            out.push(InlineSeg::Text(input));
            break;
        };

        if pos > 0 {
            out.push(InlineSeg::Text(&input[..pos]));
            input = &input[pos..];
        }

        if input.starts_with('`') {
            if let Some(end) = input[1..].find('`') {
                out.push(InlineSeg::Code(&input[1..1 + end]));
                input = &input[2 + end..];
                continue;
            }
            out.push(InlineSeg::Text("`"));
            input = &input[1..];
        } else if input.starts_with('[') {
            if let Some(close_brack) = input[1..].find("](") {
                let label = &input[1..1 + close_brack];
                let after_open_paren = &input[3 + close_brack..];
                if let Some(close_paren) = after_open_paren.find(')') {
                    let url = &after_open_paren[..close_paren];
                    if url.starts_with("https://") || url.starts_with("http://") {
                        out.push(InlineSeg::Link(label, url));
                        input = &after_open_paren[close_paren + 1..];
                        continue;
                    }
                }
            }
            out.push(InlineSeg::Text("["));
            input = &input[1..];
        }
    }
    out
}

#[component]
fn InlineProse(text: &'static str) -> Element {
    let segments = parse_inline(text);
    rsx! {
        for (i, seg) in segments.into_iter().enumerate() {
            match seg {
                InlineSeg::Text(t) => rsx! { "{t}" },
                InlineSeg::Code(c) => rsx! {
                    code { key: "ic-{i}", class: "inline-code", "{c}" }
                },
                InlineSeg::Link(label, url) => rsx! {
                    a {
                        key: "il-{i}",
                        class: "article-ref-link",
                        href: "{url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "{label}"
                    }
                },
            }
        }
    }
}

fn js_escape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

/// Tactile shellsession / Rust / TOML code window with one-click copy.
#[component]
fn CodeWindow(lang: &'static str, code: &'static str) -> Element {
    let mut copied = use_signal(|| false);

    rsx! {
        div { class: "code-win",
            div { class: "code-win-head",
                span { class: "code-win-lang", "{lang}" }
                button {
                    class: if copied() { "code-win-copy is-copied" } else { "code-win-copy" },
                    r#type: "button",
                    title: "Copy snippet",
                    aria_label: "Copy code snippet",
                    onclick: move |_| {
                        let escaped = js_escape_string(code);
                        let js = format!(
                            "navigator.clipboard && navigator.clipboard.writeText('{escaped}').catch(() => {{}});"
                        );
                        document::eval(&js);
                        copied.set(true);
                        spawn(async move {
                            let mut t = document::eval("setTimeout(() => dioxus.send(true), 1600);");
                            let _ = t.recv::<bool>().await;
                            copied.set(false);
                        });
                    },
                    if copied() {
                        svg {
                            width: "14",
                            height: "14",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2.4",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            path { d: "M20 6 L9 17 L4 12" }
                        }
                    } else {
                        svg {
                            width: "14",
                            height: "14",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            rect { x: "9", y: "9", width: "11", height: "11", rx: "2" }
                            path { d: "M5 15 H4 a2 2 0 0 1 -2 -2 V4 a2 2 0 0 1 2 -2 h9 a2 2 0 0 1 2 2 v1" }
                        }
                    }
                }
            }
            pre { class: "code-win-pre",
                code { "{code}" }
            }
        }
    }
}

/// Interactive 3-column Article Reader:
/// - Left rail: Recent Posts switcher + back to all posts
/// - Center lane: Expanded open editorial prose + code windows + notebooks
/// - Right rail: Moving sticky Reading Guide with live scroll progress & remaining count
#[component]
fn ArticleReader(
    slug: &'static str,
    on_back: EventHandler<()>,
    on_select_post: EventHandler<&'static str>,
) -> Element {
    let Some(post_idx) = BLOG_POSTS.iter().position(|p| p.slug == slug) else {
        return rsx! {};
    };
    let post = &BLOG_POSTS[post_idx];
    let newer_post = post_idx.checked_sub(1).and_then(|i| BLOG_POSTS.get(i));
    let older_post = BLOG_POSTS.get(post_idx + 1);

    let mut active_sec = use_signal(|| 0usize);
    let mut read_pct = use_signal(|| 0u32);
    let mut copied_post_link = use_signal(|| false);

    // Collect Overview + every Heading block in order
    let mut sections: Vec<(usize, &'static str)> = vec![(0, "Overview")];
    let mut heading_counter = 0usize;
    let mut block_heading_ids: Vec<Option<usize>> = Vec::with_capacity(post.blocks.len());
    for block in post.blocks {
        if let ArticleBlock::Heading(h) = block {
            heading_counter += 1;
            sections.push((heading_counter, *h));
            block_heading_ids.push(Some(heading_counter));
        } else {
            block_heading_ids.push(None);
        }
    }

    let total_sections = sections.len();

    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                if (window.__ajmArticleScrollHandler) {
                    window.removeEventListener('scroll', window.__ajmArticleScrollHandler);
                }

                let lastSec = -1;
                let lastPct = -1;
                let ticking = false;

                const evaluate = () => {
                    ticking = false;
                    const art = document.getElementById('article-shell');
                    if (!art) return;

                    const artRect = art.getBoundingClientRect();
                    const scrollable = Math.max(1, art.offsetHeight - window.innerHeight * 0.55);
                    const scrolled = Math.max(0, 120 - artRect.top);
                    const atBottom = (window.innerHeight + window.scrollY) >= (document.documentElement.scrollHeight - 24);
                    const pct = atBottom ? 100 : Math.min(100, Math.max(0, Math.round((scrolled / scrollable) * 100)));

                    const anchors = Array.from(art.querySelectorAll('[data-art-sec]'));
                    let curSec = 0;
                    if (atBottom && anchors.length > 0) {
                        curSec = anchors.length - 1;
                    } else {
                        const threshold = 165;
                        anchors.forEach((el, i) => {
                            if (el.getBoundingClientRect().top <= threshold) {
                                curSec = i;
                            }
                        });
                    }

                    if (curSec !== lastSec || pct !== lastPct) {
                        lastSec = curSec;
                        lastPct = pct;
                        dioxus.send([curSec, pct]);
                    }
                };

                const onScroll = () => {
                    if (!ticking) {
                        ticking = true;
                        requestAnimationFrame(evaluate);
                    }
                };

                window.__ajmArticleScrollHandler = onScroll;
                window.addEventListener('scroll', onScroll, { passive: true });
                requestAnimationFrame(evaluate);
                "#,
            );

            while let Ok((sec, pct)) = eval.recv::<(usize, u32)>().await {
                if sec < total_sections {
                    active_sec.set(sec);
                }
                read_pct.set(pct);
            }
        });
    });

    let cur = active_sec();
    let pct = read_pct();
    let remaining = total_sections.saturating_sub(cur + 1);
    let status_text = if pct >= 96 {
        "Finished reading ✓".to_string()
    } else if remaining == 0 {
        "Final section".to_string()
    } else if remaining == 1 {
        "1 section left to read".to_string()
    } else {
        format!("{remaining} sections left to read")
    };

    rsx! {
        div { class: "article-layout",
            // Column 1 (Left): Recent Posts rail + back link
            aside { class: "article-posts-rail", aria_label: "Recent blog posts",
                button {
                    class: "rail-back-btn",
                    r#type: "button",
                    onclick: move |_| {
                        document::eval(
                            "if (window.__ajmArticleScrollHandler) { window.removeEventListener('scroll', window.__ajmArticleScrollHandler); } window.scrollTo({ top: 0, behavior: 'instant' });",
                        );
                        on_back.call(());
                    },
                    "← All posts"
                }

                div { class: "rail-section-kicker", "Recent Posts" }

                nav { class: "rail-posts-list",
                    for item in BLOG_POSTS {
                        {
                            let item_slug = item.slug;
                            let is_current = item_slug == post.slug;
                            rsx! {
                                button {
                                    key: "rail-{item_slug}",
                                    class: if is_current { "rail-post-item is-active" } else { "rail-post-item" },
                                    r#type: "button",
                                    aria_current: if is_current { "page" } else { "false" },
                                    onclick: move |_| {
                                        if !is_current {
                                            on_select_post.call(item_slug);
                                        }
                                    },
                                    span { class: "rail-post-date", "{item.date}" }
                                    span { class: "rail-post-title", "{item.title}" }
                                }
                            }
                        }
                    }
                }
            }

            // Column 2 (Center): Expanded, open editorial article lane
            article { id: "article-shell", class: "article-shell",
                header { id: "art-sec-0", class: "article-head", "data-art-sec": "0",
                    div { class: "article-meta-row",
                        span { class: "article-topic", "{post.topic}" }
                        div { class: "article-meta-right",
                            span { class: "blog-meta-mono", "{post.date} · {post.read_time}" }
                            button {
                                class: if copied_post_link() { "drawer-share-btn is-copied" } else { "drawer-share-btn" },
                                r#type: "button",
                                title: "Copy direct hyperlink to this essay",
                                onclick: move |_| {
                                    let bslug = post.slug;
                                    let js = format!(
                                        "const u = window.location.origin + window.location.pathname + '?blog={bslug}'; navigator.clipboard && navigator.clipboard.writeText(u).catch(() => {{}});"
                                    );
                                    document::eval(&js);
                                    copied_post_link.set(true);
                                    spawn(async move {
                                        let mut t = document::eval("setTimeout(() => dioxus.send(true), 1800);");
                                        let _ = t.recv::<bool>().await;
                                        copied_post_link.set(false);
                                    });
                                },
                                if copied_post_link() {
                                    "Copied ✓"
                                } else {
                                    "Copy link"
                                }
                            }
                        }
                    }
                    h1 { class: "article-title",
                        RichTitle { title: post.title }
                    }
                    p { class: "article-subtitle", "{post.subtitle}" }
                    div { class: "chip-row",
                        for tag in post.tags {
                            span { class: "chip", key: "{tag}", "{tag}" }
                        }
                    }
                }

                div { class: "article-prose",
                    for (idx, block) in post.blocks.iter().enumerate() {
                        match block {
                            ArticleBlock::Heading(h) => {
                                let hid = block_heading_ids[idx].unwrap_or(0);
                                let el_id = format!("art-sec-{hid}");
                                rsx! {
                                    h2 {
                                        key: "h-{idx}",
                                        id: "{el_id}",
                                        class: "article-h2",
                                        "data-art-sec": "{hid}",
                                        InlineProse { text: *h }
                                    }
                                }
                            }
                            ArticleBlock::Paragraph(p) => rsx! {
                                p { key: "p-{idx}",
                                    InlineProse { text: *p }
                                }
                            },
                            ArticleBlock::Code { lang, code } => rsx! {
                                CodeWindow { key: "cw-{idx}", lang: *lang, code: *code }
                            },
                            ArticleBlock::ArchitectureFlow(flow) => rsx! {
                                div { key: "f-{idx}", class: "article-flow-wrap",
                                    div { class: "drawer-block-label", "Architecture Flow" }
                                    div { class: "drawer-flow", "{flow}" }
                                }
                            },
                            ArticleBlock::HexagonalSketch => rsx! {
                                div { key: "s-{idx}", class: "article-nb-wrap",
                                    HexagonalNotebookSketch {}
                                }
                            },
                            ArticleBlock::WorkspaceLayoutSketch => rsx! {
                                div { key: "ws-{idx}", class: "article-nb-wrap",
                                    WorkspaceLayoutNotebookSketch {}
                                }
                            },
                            ArticleBlock::AsyncCacheSketch => rsx! {
                                div { key: "ac-{idx}", class: "article-nb-wrap",
                                    AsyncCacheNotebookSketch {}
                                }
                            },
                            ArticleBlock::OnnxPoolSketch => rsx! {
                                div { key: "ox-{idx}", class: "article-nb-wrap",
                                    OnnxPoolNotebookSketch {}
                                }
                            },
                            ArticleBlock::CpuExecutionRaceSketch => rsx! {
                                div { key: "cr-{idx}", class: "article-nb-wrap",
                                    CpuExecutionRaceSketch {}
                                }
                            },
                            ArticleBlock::MemoryLayoutRaceSketch => rsx! {
                                div { key: "mr-{idx}", class: "article-nb-wrap",
                                    MemoryLayoutRaceSketch {}
                                }
                            },
                            ArticleBlock::Bullets(items) => rsx! {
                                div { key: "b-{idx}", class: "article-point-grid",
                                    for (pi, (label, body)) in items.iter().enumerate() {
                                        {
                                            let tone_cls = match pi % 4 {
                                                0 => "article-point-card pt-sage",
                                                1 => "article-point-card pt-lavender",
                                                2 => "article-point-card pt-peach",
                                                _ => "article-point-card pt-butter",
                                            };
                                            rsx! {
                                                div { key: "{label}", class: "{tone_cls}",
                                                    div { class: "article-point-head",
                                                        span { class: "article-point-badge", "{label}" }
                                                    }
                                                    p { class: "article-point-body", "{body}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                            ArticleBlock::FieldNotes {
                                stamp,
                                comparisons,
                                callouts,
                                sticky_notes,
                            } => rsx! {
                                div { key: "n-{idx}", class: "article-nb-wrap",
                                    NotebookFieldNotes {
                                        stamp: *stamp,
                                        comparisons: *comparisons,
                                        callouts: *callouts,
                                        sticky_notes: *sticky_notes,
                                    }
                                }
                            },
                        }
                    }
                }

                // Minimal Footer: Back to Top + Newer/Older Essay Navigation (no repeated tags)
                footer { class: "article-footer",
                    div { class: "article-foot-top",
                        button {
                            class: "back-top-btn",
                            r#type: "button",
                            onclick: move |_| {
                                document::eval("window.scrollTo({ top: 0, behavior: 'smooth' });");
                            },
                            "↑ Back to top"
                        }
                    }

                    div { class: "post-nav",
                        if let Some(newer) = newer_post {
                            {
                                let nslug = newer.slug;
                                rsx! {
                                    button {
                                        class: "post-nav-card is-prev",
                                        r#type: "button",
                                        onclick: move |_| on_select_post.call(nslug),
                                        span { class: "post-nav-kicker", "← Newer essay · {newer.date}" }
                                        span { class: "post-nav-title", "{newer.title}" }
                                    }
                                }
                            }
                        } else {
                            div {}
                        }

                        if let Some(older) = older_post {
                            {
                                let oslug = older.slug;
                                rsx! {
                                    button {
                                        class: "post-nav-card is-next",
                                        r#type: "button",
                                        onclick: move |_| on_select_post.call(oslug),
                                        span { class: "post-nav-kicker", "Older essay · {older.date} →" }
                                        span { class: "post-nav-title", "{older.title}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Column 3 (Right): Moving sticky Reading Guide
            aside { class: "article-toc", aria_label: "Article sections",
                div { class: "toc-head",
                    span { class: "toc-kicker", "Reading Guide" }
                    span { class: "toc-pct", "{pct}%" }
                }

                div { class: "toc-bar-track", aria_hidden: "true",
                    div { class: "toc-bar-fill", style: "width: {pct}%;" }
                }

                nav { class: "toc-list",
                    div { class: "toc-spine", aria_hidden: "true",
                        div { class: "toc-spine-fill", style: "height: {pct}%;" }
                    }
                    for (sec_idx, title) in sections {
                        {
                            let state_cls = if sec_idx < cur {
                                "toc-item is-done"
                            } else if sec_idx == cur {
                                "toc-item is-active"
                            } else {
                                "toc-item is-upcoming"
                            };
                            let target_id = format!("art-sec-{sec_idx}");
                            rsx! {
                                button {
                                    key: "toc-{sec_idx}",
                                    class: "{state_cls}",
                                    r#type: "button",
                                    aria_current: if sec_idx == cur { "location" } else { "false" },
                                    onclick: move |_| {
                                        active_sec.set(sec_idx);
                                        let js = format!(
                                            "const el = document.getElementById('{target_id}'); if (el) el.scrollIntoView({{ behavior: 'smooth', block: 'start' }});"
                                        );
                                        document::eval(&js);
                                    },
                                    span { class: "toc-node", aria_hidden: "true",
                                        if sec_idx < cur { "✓" } else { "" }
                                    }
                                    span { class: "toc-label",
                                        InlineProse { text: title }
                                    }
                                }
                            }
                        }
                    }
                }

                div {
                    class: if pct >= 96 { "toc-foot is-complete" } else { "toc-foot" },
                    "{status_text}"
                }
            }
        }
    }
}

/// Dedicated standalone Blog / Writing page with:
/// 1) Searchable Chronological Timeline (searches titles, topics, and tags)
/// 2) By-Topic Indented Tree Index (grouped by subject with vertical guides & year)
/// 3) 3-column Article Reader with Left Recent Posts, Center Open Editorial Prose, Right Reading Guide
#[component]
pub fn BlogView(
    mut active_slug: Signal<Option<&'static str>>,
    on_back: EventHandler<()>,
) -> Element {
    let mut layout_mode = use_signal(|| BlogLayoutMode::Timeline);
    let mut search_query = use_signal(String::new);

    let raw_q = search_query();
    let q_trimmed = raw_q.trim().to_lowercase();

    let matching_posts: Vec<&crate::data::BlogPost> = BLOG_POSTS
        .iter()
        .filter(|post| {
            q_trimmed.is_empty()
                || post.title.to_lowercase().contains(&q_trimmed)
                || post.subtitle.to_lowercase().contains(&q_trimmed)
                || post.topic.to_lowercase().contains(&q_trimmed)
                || post.date.to_lowercase().contains(&q_trimmed)
                || post.tags.iter().any(|t| t.to_lowercase().contains(&q_trimmed))
        })
        .collect();

    // Unique topic groups among matching posts
    let mut published_topics: Vec<&'static str> = Vec::new();
    for post in &matching_posts {
        if !published_topics.contains(&post.topic) {
            published_topics.push(post.topic);
        }
    }

    let wrap_cls = if active_slug().is_some() {
        "blog-wrap reading-mode"
    } else {
        "blog-wrap"
    };

    rsx! {
        div { class: "blog-page",
            div { class: "{wrap_cls}",
                if let Some(slug) = active_slug() {
                    ArticleReader {
                        key: "{slug}",
                        slug,
                        on_back: move |_| active_slug.set(None),
                        on_select_post: move |new_slug| {
                            active_slug.set(Some(new_slug));
                            document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
                        },
                    }
                } else {
                    // Blog Index Header
                    div { class: "blog-top-bar",
                        button {
                            class: "text-btn",
                            r#type: "button",
                            onclick: move |_| on_back.call(()),
                            "← Back home"
                        }

                        div { class: "blog-mode-switch", role: "tablist", aria_label: "Blog layout",
                            button {
                                class: if layout_mode() == BlogLayoutMode::Timeline { "mode-pill active" } else { "mode-pill" },
                                r#type: "button",
                                role: "tab",
                                aria_selected: "{layout_mode() == BlogLayoutMode::Timeline}",
                                onclick: move |_| layout_mode.set(BlogLayoutMode::Timeline),
                                "Latest (Timeline)"
                            }
                            button {
                                class: if layout_mode() == BlogLayoutMode::ByTopic { "mode-pill active" } else { "mode-pill" },
                                r#type: "button",
                                role: "tab",
                                aria_selected: "{layout_mode() == BlogLayoutMode::ByTopic}",
                                onclick: move |_| layout_mode.set(BlogLayoutMode::ByTopic),
                                "By Topic"
                            }
                        }
                    }

                    header { class: "blog-header",
                        h1 {
                            span { class: "hl-mark", "Notes" }
                            " & Essays"
                        }
                        p { class: "blog-intro",
                            "A quiet place to write down what I'm learning — mostly about production search, Rust for ML, latency mysteries, and evaluating AI systems. Newer posts sit at the top with their date on the left."
                        }
                    }

                    // Clean search bar matching titles, topics, and tags (without clickable tag-wall clutter)
                    div { class: "blog-search-wrap",
                        svg {
                            class: "blog-search-ico",
                            width: "16",
                            height: "16",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            circle { cx: "11", cy: "11", r: "7" }
                            path { d: "M20 20 L16.2 16.2" }
                        }
                        input {
                            class: "blog-search-input",
                            r#type: "search",
                            placeholder: "Search essays by title, topic, or tag (e.g. Rust, Axum, ONNX)...",
                            value: "{raw_q}",
                            oninput: move |evt| search_query.set(evt.value()),
                        }
                        if !raw_q.is_empty() {
                            button {
                                class: "blog-search-clear",
                                r#type: "button",
                                title: "Clear search",
                                aria_label: "Clear search",
                                onclick: move |_| search_query.set(String::new()),
                                "×"
                            }
                        }
                    }

                    if matching_posts.is_empty() {
                        div { class: "blog-empty",
                            p { "No essays matched \"{raw_q}\"." }
                            button {
                                class: "btn btn-ghost",
                                r#type: "button",
                                onclick: move |_| search_query.set(String::new()),
                                "Clear search"
                            }
                        }
                    } else if layout_mode() == BlogLayoutMode::Timeline {
                        div { class: "blog-timeline-list",
                            for post in matching_posts {
                                {
                                    let slug = post.slug;
                                    rsx! {
                                        button {
                                            key: "{slug}",
                                            class: "blog-tl-row clickable",
                                            r#type: "button",
                                            onclick: move |_| {
                                                active_slug.set(Some(slug));
                                                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
                                            },
                                            div { class: "blog-tl-date", "{post.date}" }
                                            div { class: "blog-tl-body",
                                                div { class: "blog-tl-topic", "{post.topic} · {post.read_time}" }
                                                h2 { class: "blog-tl-title",
                                                    RichTitle { title: post.title }
                                                }
                                                p { class: "blog-tl-sub", "{post.subtitle}" }
                                                span { class: "blog-read-cue", "Read essay →" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "topic-tree",
                            div { class: "tree-root-label", "Published Articles" }
                            div { class: "tree-branch",
                                for group in published_topics {
                                    div { class: "tree-group", key: "{group}",
                                        div { class: "tree-group-title", "{group}" }
                                        div { class: "tree-items",
                                            for post in matching_posts.iter().copied().filter(|p| p.topic == group) {
                                                {
                                                    let slug = post.slug;
                                                    rsx! {
                                                        button {
                                                            key: "{slug}",
                                                            class: "tree-item clickable",
                                                            r#type: "button",
                                                            onclick: move |_| {
                                                                active_slug.set(Some(slug));
                                                                document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
                                                            },
                                                            span { class: "tree-item-title", "{post.title}" }
                                                            span { class: "tree-item-year", " ({post.year})" }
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
                }
            }
        }
    }
}
