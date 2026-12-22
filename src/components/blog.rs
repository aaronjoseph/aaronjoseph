use dioxus::prelude::*;

use crate::components::systems::{NotebookFieldNotes, RichTitle};
use crate::data::{ArchFocus, ArticleBlock, ArticleReference, BLOG_POSTS};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BlogLayoutMode {
    Timeline,
    ByTopic,
}

#[derive(Clone, Copy)]
struct EmbToken {
    id: usize,
    word: &'static str,
    color: &'static str,
    plot: bool,
    start: [f32; 4],
    end: [f32; 4],
}

const EMB_VOCAB: &[EmbToken] = &[
    EmbToken { id: 0, word: "<pad>", color: "#848292", plot: true, start: [0.00, 0.00, 0.00, 0.00], end: [0.00, 0.00, 0.00, 0.00] },
    EmbToken { id: 1, word: "<bos>", color: "#5b7c99", plot: false, start: [-0.31, 0.52, -0.18, 0.32], end: [-0.21, 0.44, -0.18, 0.32] },
    EmbToken { id: 2, word: "<eos>", color: "#5b7c99", plot: true, start: [0.55, 0.15, 0.41, -0.29], end: [-0.55, -0.52, 0.44, -0.31] },
    EmbToken { id: 3, word: "<unk>", color: "#848292", plot: false, start: [-0.35, -0.12, 0.09, 0.27], end: [-0.35, -0.12, 0.09, 0.27] },
    EmbToken { id: 4, word: "<mask>", color: "#848292", plot: false, start: [0.05, 0.29, -0.44, -0.15], end: [0.05, 0.29, -0.44, -0.15] },
    EmbToken { id: 5, word: "<sep>", color: "#848292", plot: false, start: [-0.14, 0.11, 0.52, -0.08], end: [-0.14, 0.11, 0.52, -0.08] },
    EmbToken { id: 6, word: "red", color: "#d97c60", plot: true, start: [0.62, -0.55, -0.34, 0.48], end: [-0.74, 0.61, 0.22, -0.19] },
    EmbToken { id: 7, word: "running", color: "#7b7296", plot: true, start: [-0.15, -0.32, 0.61, -0.40], end: [0.14, -0.68, -0.46, 0.35] },
    EmbToken { id: 8, word: "shoes", color: "#3f7c66", plot: true, start: [-0.70, 0.25, 0.44, -0.51], end: [0.78, 0.42, -0.31, 0.65] },
    EmbToken { id: 9, word: "blue", color: "#d97c60", plot: true, start: [-0.48, -0.62, 0.52, 0.17], end: [-0.66, 0.50, 0.28, -0.24] },
    EmbToken { id: 10, word: "boots", color: "#3f7c66", plot: true, start: [0.22, 0.72, -0.58, -0.12], end: [0.70, 0.30, -0.27, 0.59] },
];

fn lerp_vec4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

fn cosine_vec4(a: [f32; 4], b: [f32; 4]) -> f32 {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let na = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2] + a[3] * a[3]).sqrt();
    let nb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2] + b[3] * b[3]).sqrt();
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

/// Interactive Token Embedding Table + 2D Vector Space + Training Slider lab.
#[component]
fn TokenEmbeddingLab() -> Element {
    let mut progress = use_signal(|| 100u32);
    let mut selected_id = use_signal(|| 8usize);
    let mut selected_cell = use_signal(|| Some((0usize, 2usize)));

    let t = (progress() as f32) / 100.0;
    let step = (t * 250.0).round() as u32;
    let phase = if step == 0 {
        "Init (Random)"
    } else if step < 140 {
        "Learning"
    } else {
        "Clustered"
    };

    let batch: [[usize; 4]; 2] = [[6, 7, 8, 2], [9, 10, 2, 0]];
    let sel_tok = &EMB_VOCAB[selected_id()];
    let sel_vec = lerp_vec4(sel_tok.start, sel_tok.end, t);

    let vec_by_id = |id: usize| lerp_vec4(EMB_VOCAB[id].start, EMB_VOCAB[id].end, t);
    let sim_pairs: [(&str, &str, &str, f32); 4] = [
        ("shoes", "boots", "Related (footwear)", cosine_vec4(vec_by_id(8), vec_by_id(10))),
        ("red", "blue", "Related (colors)", cosine_vec4(vec_by_id(6), vec_by_id(9))),
        ("shoes", "red", "Different roles", cosine_vec4(vec_by_id(8), vec_by_id(6))),
        ("<pad>", "shoes", "Zero vector (pad)", cosine_vec4(vec_by_id(0), vec_by_id(8))),
    ];

    let cx = 240.0_f32;
    let cy = 135.0_f32;
    let sx = 190.0_f32;
    let sy = 108.0_f32;
    let cluster_op = if t > 0.6 {
        format!("{:.2}", ((t - 0.6) / 0.4) * 0.22)
    } else {
        "0.00".to_string()
    };

    rsx! {
        div { class: "nb-sheet tf-lab-sheet",
            div { class: "nb-sheet-head tf-lab-head",
                span { class: "nb-stamp", "Interactive Lab · nn.Embedding(V=11, D=16, padding_idx=0)" }
                div { class: "tf-slider-wrap",
                    label { class: "tf-slider-lbl", r#for: "tf-train-slider", "Training" }
                    input {
                        id: "tf-train-slider",
                        class: "tf-slider",
                        r#type: "range",
                        min: "0",
                        max: "100",
                        value: "{progress()}",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<u32>() {
                                progress.set(v);
                            }
                        },
                    }
                    span { class: "tf-step-pill", "Step {step} · {phase}" }
                }
            }

            // Batch token selector
            div { class: "tf-batch-box",
                div { class: "tf-batch-meta",
                    span { "Click any token in src [2, 4] → x_tokens [2, 4, D]" }
                    span { class: "tf-mono-hint", "d0 & d1 drive the 2D plot" }
                }
                for (r, row_ids) in batch.iter().enumerate() {
                    div { key: "brow-{r}", class: "tf-batch-row",
                        span { class: "tf-row-tag", "Row {r}:" }
                        div { class: "tf-chip-group",
                            for (c, &tid) in row_ids.iter().enumerate() {
                                {
                                    let tok = &EMB_VOCAB[tid];
                                    let is_sel = selected_cell() == Some((r, c));
                                    rsx! {
                                        button {
                                            key: "bcell-{r}-{c}",
                                            r#type: "button",
                                            class: if is_sel { "tf-tok-btn is-selected" } else { "tf-tok-btn" },
                                            onclick: move |_| {
                                                selected_id.set(tid);
                                                selected_cell.set(Some((r, c)));
                                            },
                                            "{tok.word} ({tid})"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Main 2-column workspace: Table left, 2D plot + bars + cosine right
            div { class: "tf-lab-grid",
                // Left: Embedding Table
                div { class: "tf-card",
                    div { class: "tf-card-head",
                        span { class: "tf-card-title", "Embedding Table · weight [11, D]" }
                        span { class: "tf-pad-badge", "padding_idx = 0" }
                    }
                    div { class: "tf-table-scroll",
                        table { class: "tf-emb-table",
                            thead {
                                tr {
                                    th { "ID" }
                                    th { "Token" }
                                    th { "d0" }
                                    th { "d1" }
                                    th { "d2" }
                                    th { "d3" }
                                }
                            }
                            tbody {
                                for tok in EMB_VOCAB {
                                    {
                                        let v = lerp_vec4(tok.start, tok.end, t);
                                        let is_sel = tok.id == selected_id();
                                        let tid = tok.id;
                                        rsx! {
                                            tr {
                                                key: "erow-{tid}",
                                                class: if is_sel { "is-selected" } else { "" },
                                                onclick: move |_| {
                                                    selected_id.set(tid);
                                                    selected_cell.set(None);
                                                },
                                                td { "{tid}" }
                                                td { class: "tf-tok-cell", "{tok.word}" }
                                                td { "{v[0]:+.2}" }
                                                td { "{v[1]:+.2}" }
                                                td { "{v[2]:+.2}" }
                                                td { "{v[3]:+.2}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Right: 2D Space + Vector Bars & Cosine Readout
                div { class: "tf-right-col",
                    div { class: "tf-card",
                        div { class: "tf-card-head",
                            span { class: "tf-card-title", "2D Embedding Space (d0 vs d1)" }
                            div { class: "tf-legend",
                                span { class: "tf-leg-item", span { class: "tf-dot", style: "background:#d97c60" } "Colors" }
                                span { class: "tf-leg-item", span { class: "tf-dot", style: "background:#3f7c66" } "Footwear" }
                                span { class: "tf-leg-item", span { class: "tf-dot", style: "background:#7b7296" } "Action" }
                                span { class: "tf-leg-item", span { class: "tf-dot", style: "background:#5b7c99" } "<eos>" }
                            }
                        }
                        div { class: "tf-svg-box",
                            svg {
                                view_box: "0 0 480 270",
                                class: "tf-scatter-svg",
                                role: "img",
                                "aria-label": "2D token embedding vector space",
                                line { x1: "22", y1: "{cy}", x2: "458", y2: "{cy}", stroke: "rgba(50,50,61,0.16)", stroke_dasharray: "4 4" }
                                line { x1: "{cx}", y1: "18", x2: "{cx}", y2: "252", stroke: "rgba(50,50,61,0.16)", stroke_dasharray: "4 4" }
                                text { x: "454", y: "{cy - 6.0}", text_anchor: "end", font_size: "11", fill: "#6e6c7c", "d0" }
                                text { x: "{cx + 7.0}", y: "28", font_size: "11", fill: "#6e6c7c", "d1" }

                                ellipse { cx: "{cx - 0.70 * sx}", cy: "{cy - 0.56 * sy}", rx: "50", ry: "32", fill: "#d97c60", opacity: "{cluster_op}" }
                                ellipse { cx: "{cx + 0.74 * sx}", cy: "{cy - 0.36 * sy}", rx: "50", ry: "32", fill: "#3f7c66", opacity: "{cluster_op}" }

                                for tok in EMB_VOCAB.iter().filter(|e| e.plot) {
                                    {
                                        let v = lerp_vec4(tok.start, tok.end, t);
                                        let px = cx + v[0] * sx;
                                        let py = cy - v[1] * sy;
                                        let is_sel = tok.id == selected_id();
                                        let tid = tok.id;
                                        let lx = px + 10.0;
                                        let ly = if tid == 0 { py + 15.0 } else { py + 4.0 };
                                        let r = if tid == 0 { "5" } else { "7" };
                                        rsx! {
                                            g {
                                                key: "pt-{tid}",
                                                class: "tf-svg-pt",
                                                onclick: move |_| {
                                                    selected_id.set(tid);
                                                    selected_cell.set(None);
                                                },
                                                line {
                                                    x1: "{cx}", y1: "{cy}", x2: "{px}", y2: "{py}",
                                                    stroke: "{tok.color}",
                                                    stroke_width: if is_sel { "2.4" } else { "1.4" },
                                                    opacity: if is_sel { "0.85" } else { "0.42" },
                                                }
                                                if is_sel {
                                                    circle { cx: "{px}", cy: "{py}", r: "11.5", fill: "none", stroke: "#3f7c66", stroke_width: "2" }
                                                }
                                                circle { cx: "{px}", cy: "{py}", r: "{r}", fill: "{tok.color}" }
                                                text {
                                                    x: "{lx}", y: "{ly}",
                                                    font_size: "12",
                                                    font_weight: if is_sel { "700" } else { "600" },
                                                    fill: "#32323d",
                                                    "{tok.word}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "tf-sub-grid",
                        // Selected vector bars
                        div { class: "tf-card",
                            div { class: "tf-card-head",
                                span { class: "tf-card-title", "Selected · {sel_tok.word} ({sel_tok.id})" }
                            }
                            div { class: "tf-bars",
                                for (i, val) in sel_vec.iter().enumerate() {
                                    {
                                        let pct = (val.abs() * 100.0).min(100.0);
                                        let bg = if *val >= 0.0 { "#3f7c66" } else { "#d97c60" };
                                        rsx! {
                                            div { key: "bar-{i}", class: "tf-bar-row",
                                                div { class: "tf-bar-lbls",
                                                    span { "d{i}" }
                                                    span { "{val:+.2}" }
                                                }
                                                div { class: "tf-bar-track",
                                                    div { class: "tf-bar-fill", style: "width:{pct:.0}%; background:{bg};" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Cosine similarity readout
                        div { class: "tf-card",
                            div { class: "tf-card-head",
                                span { class: "tf-card-title", "Cosine Similarity (d0–d3)" }
                            }
                            div { class: "tf-sim-list",
                                for (a, b, note, sim) in sim_pairs {
                                    {
                                        let cls = if sim > 0.7 {
                                            "tf-sim-val is-high"
                                        } else if sim < 0.0 {
                                            "tf-sim-val is-low"
                                        } else {
                                            "tf-sim-val"
                                        };
                                        rsx! {
                                            div { key: "sim-{a}-{b}", class: "tf-sim-row",
                                                div {
                                                    div { class: "tf-sim-pair", "{a} ↔ {b}" }
                                                    div { class: "tf-sim-note", "{note}" }
                                                }
                                                span { class: "{cls}", "{sim:+.2}" }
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

/// Live animated PlanetScale-style SVG walking one batch (`red running shoes`) through
/// the Transformer forward pass with exact tensor shapes at each stage.
#[component]
fn TransformerFlowSketch() -> Element {
    let mut paused = use_signal(|| false);

    use_effect(move || {
        document::eval(
            r#"
            (function() {
                const root = document.getElementById('tf-flow-visual');
                if (!root || root.dataset.bound === '1') return;
                root.dataset.bound = '1';

                const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
                const wire = root.querySelector('#tf-wire');
                const pkt = root.querySelector('#tf-pkt');
                const stages = Array.from(root.querySelectorAll('[data-tf-stage]'));
                const shapeReadout = root.querySelector('#tf-shape-readout');
                if (!wire || !pkt) return;

                const shapes = [
                    'src [2, 4] · u32 IDs',
                    'x [2, 4, 16] · Embed·√D + PE',
                    'weights [2, 4, 4, 4] · Q·Kᵀ/√Dh + Mask',
                    'h [2, 4, 16] · Residual + LN + FFN',
                    'logits [2, 4, 11] · Vocab Scores'
                ];
                const totalLen = wire.getTotalLength();
                const cycleMs = 6400;

                const render = (p) => {
                    const pt = wire.getPointAtLength(p * totalLen);
                    pkt.setAttribute('transform', `translate(${pt.x.toFixed(1)} ${pt.y.toFixed(1)})`);
                    const idx = Math.min(stages.length - 1, Math.floor(p * stages.length));
                    stages.forEach((el, i) => el.classList.toggle('is-active', i === idx));
                    if (shapeReadout) shapeReadout.textContent = shapes[idx] || '';
                };

                if (reduced) {
                    render(0.55);
                    return;
                }

                let inView = true;
                let elapsed = 0;
                let lastTs = 0;

                const step = (ts) => {
                    if (!document.body.contains(root)) return;
                    if (!lastTs) lastTs = ts;
                    const dt = Math.min(64, ts - lastTs);
                    lastTs = ts;
                    if (root.dataset.paused !== '1' && inView) {
                        elapsed = (elapsed + dt) % cycleMs;
                        render(elapsed / cycleMs);
                    }
                    requestAnimationFrame(step);
                };

                if ('IntersectionObserver' in window) {
                    const io = new IntersectionObserver((entries) => {
                        entries.forEach((e) => { inView = e.isIntersecting; });
                    }, { threshold: 0.1 });
                    io.observe(root);
                }

                render(0.12);
                requestAnimationFrame(step);
            })();
            "#,
        );
    });

    use_effect(move || {
        let p = if paused() { "1" } else { "0" };
        let js = format!(
            "const r = document.getElementById('tf-flow-visual'); if (r) r.dataset.paused = '{p}';"
        );
        document::eval(&js);
    });

    rsx! {
        div { id: "tf-flow-visual", class: "nb-sheet anim-race-sheet",
            div { class: "nb-sheet-head",
                span { class: "nb-stamp", "Live Forward Pass · red running shoes" }
                div { class: "tf-flow-controls",
                    span { id: "tf-shape-readout", class: "anim-stat-chip", "src [2, 4] · u32 IDs" }
                    button {
                        class: "anim-ctrl-btn",
                        r#type: "button",
                        onclick: move |_| paused.toggle(),
                        if paused() { "▶ Play" } else { "❚❚ Pause" }
                    }
                }
            }

            div { class: "tf-flow-svg-wrap",
                svg {
                    view_box: "0 0 840 164",
                    class: "tf-flow-svg",
                    role: "img",
                    "aria-label": "Animated Transformer forward pass from token IDs to vocabulary logits",
                    // Connecting wire
                    path {
                        id: "tf-wire",
                        d: "M 84 82 L 756 82",
                        fill: "none",
                        stroke: "rgba(63, 124, 102, 0.35)",
                        stroke_width: "2.5",
                        stroke_dasharray: "6 5",
                    }
                    // Stage 0: Token IDs
                    g { class: "anim-step-box is-rs", "data-tf-stage": "0",
                        rect { x: "14", y: "34", width: "140", height: "96", rx: "14" }
                        text { x: "84", y: "66", text_anchor: "middle", font_size: "12.5", font_weight: "700", "1. Token IDs" }
                        text { x: "84", y: "88", text_anchor: "middle", font_size: "11", font_family: "var(--font-mono)", "[6, 7, 8, 2]" }
                        text { x: "84", y: "110", text_anchor: "middle", font_size: "10.5", fill: "#6e6c7c", "shape [2, 4]" }
                    }
                    // Stage 1: Embed + PE
                    g { class: "anim-step-box is-rs", "data-tf-stage": "1",
                        rect { x: "180", y: "34", width: "144", height: "96", rx: "14" }
                        text { x: "252", y: "66", text_anchor: "middle", font_size: "12.5", font_weight: "700", "2. Embed + PE" }
                        text { x: "252", y: "88", text_anchor: "middle", font_size: "11", font_family: "var(--font-mono)", "E[id]·√D + sin/cos" }
                        text { x: "252", y: "110", text_anchor: "middle", font_size: "10.5", fill: "#6e6c7c", "shape [2, 4, 16]" }
                    }
                    // Stage 2: Multi-Head Attention
                    g { class: "anim-step-box", "data-tf-stage": "2",
                        rect { x: "350", y: "34", width: "148", height: "96", rx: "14" }
                        text { x: "424", y: "66", text_anchor: "middle", font_size: "12.5", font_weight: "700", "3. Multi-Head Attn" }
                        text { x: "424", y: "88", text_anchor: "middle", font_size: "11", font_family: "var(--font-mono)", "softmax(QKᵀ/√Dh+M)" }
                        text { x: "424", y: "110", text_anchor: "middle", font_size: "10.5", fill: "#6e6c7c", "4 heads · [2,4,4,4]" }
                    }
                    // Stage 3: Residual + LN + FFN
                    g { class: "anim-step-box is-rs", "data-tf-stage": "3",
                        rect { x: "524", y: "34", width: "144", height: "96", rx: "14" }
                        text { x: "596", y: "66", text_anchor: "middle", font_size: "12.5", font_weight: "700", "4. LN + FFN" }
                        text { x: "596", y: "88", text_anchor: "middle", font_size: "11", font_family: "var(--font-mono)", "16 → 32 → ReLU → 16" }
                        text { x: "596", y: "110", text_anchor: "middle", font_size: "10.5", fill: "#6e6c7c", "shape [2, 4, 16]" }
                    }
                    // Stage 4: Logits
                    g { class: "anim-step-box", "data-tf-stage": "4",
                        rect { x: "694", y: "34", width: "132", height: "96", rx: "14" }
                        text { x: "760", y: "66", text_anchor: "middle", font_size: "12.5", font_weight: "700", "5. LM Head" }
                        text { x: "760", y: "88", text_anchor: "middle", font_size: "11", font_family: "var(--font-mono)", "raw logits (V=11)" }
                        text { x: "760", y: "110", text_anchor: "middle", font_size: "10.5", fill: "#6e6c7c", "shape [2, 4, 11]" }
                    }
                    // Animated token packet
                    g { id: "tf-pkt", transform: "translate(84 82)",
                        circle { r: "8.5", fill: "#d97c60", opacity: "0.24" }
                        circle { r: "5", fill: "#d97c60", stroke: "#faf8f3", stroke_width: "1.5" }
                    }
                }
            }
            p { class: "anim-caption",
                "Attention mixes information across tokens (O(n²D)); the FFN transforms features inside each token independently."
            }
        }
    }
}

/// Handcrafted Vaswani et al. (2017) Encoder–Decoder Transformer architecture diagram
/// inside the site's warm cream ruled notebook surface, highlighting the active module
/// for each code section.
#[component]
fn TransformerArchDiagram(focus: ArchFocus) -> Element {
    let op = |active: bool| if active { "1" } else { "0.26" };
    let sw = |active: bool| if active { "2.3" } else { "1.2" };

    let hi_inputs = matches!(focus, ArchFocus::Inputs);
    let hi_emb = matches!(focus, ArchFocus::Embeddings);
    let hi_pe = matches!(focus, ArchFocus::Positional);
    let hi_enc_attn = matches!(focus, ArchFocus::Attention | ArchFocus::StacksAndHead | ArchFocus::CacheAndSearch);
    let hi_dec_masked = matches!(focus, ArchFocus::Attention | ArchFocus::StacksAndHead | ArchFocus::CacheAndSearch);
    let hi_dec_cross = matches!(focus, ArchFocus::Attention | ArchFocus::StacksAndHead);
    let hi_ffn = matches!(focus, ArchFocus::StacksAndHead | ArchFocus::CacheAndSearch);
    let hi_norm = matches!(focus, ArchFocus::StacksAndHead);
    let hi_head = matches!(focus, ArchFocus::StacksAndHead);
    let hi_enc_box = matches!(focus, ArchFocus::StacksAndHead | ArchFocus::CacheAndSearch);
    let hi_dec_box = matches!(focus, ArchFocus::StacksAndHead);

    let (kicker, title, summary, shape_chip, note) = match focus {
        ArchFocus::Inputs => (
            "Section 1 · Active Stage",
            "Inputs & Shifted Outputs",
            "Raw phrases are tokenized into integer IDs, terminated with <eos>, and right-padded with <pad> into a rectangular [B, S] batch. During training, decoder inputs are shifted right with a leading <bos>.",
            "src, target_in: [2, 4] · src_valid: [2, 4]",
            "<eos> is a real supervised target; <pad> is masked filler.",
        ),
        ArchFocus::Embeddings => (
            "Section 2 · Active Stage",
            "Input & Output Embeddings",
            "Each discrete token ID indexes one trainable D-dimensional row from nn.Embedding(V, D, padding_idx=PAD), turning arbitrary dictionary IDs into dense geometry that attention can compare.",
            "weight: [11, 16] → x_tokens: [2, 4, 16]",
            "padding_idx=0 pins row 0 to zeros before positional encodings.",
        ),
        ArchFocus::Positional => (
            "Section 3 · Active Stage",
            "Sinusoidal Positional Encoding (⊕)",
            "Self-attention is permutation-invariant on its own. Scaling embeddings by √D and adding fixed sin/cos waves injects exact token order before entering the first layer.",
            "x = emb(ids) * √D + pe[:S] → [2, 4, 16]",
            "Adding PE turns <pad> rows nonzero — downstream masks are still required.",
        ),
        ArchFocus::Attention => (
            "Section 4 · Active Stage",
            "Multi-Head, Masked & Cross-Attention",
            "Every attention block computes softmax(Q · Kᵀ / √Dh + M) · V. Encoder self-attention uses a padding mask; decoder self-attention combines padding + causal masks to prevent future leakage.",
            "Q, K, V: [B, H, S, Dh] · scores: [B, H, S, S]",
            "Mask polarity matters: blocked keys get -inf before softmax.",
        ),
        ArchFocus::StacksAndHead => (
            "Section 5 · Active Stage",
            "N× Encoder–Decoder Stacks, Add & Norm, FFN & Head",
            "Two encoder layers build contextual memory; two decoder layers attend causally to targets and cross-attend to memory. Residuals + LayerNorm stabilize depth, and Linear + Softmax project to V=11 logits.",
            "2 layers · D=16 · H=4 · D_ff=32 · 11,115 params",
            "CrossEntropyLoss takes raw Linear logits (not Softmax probabilities).",
        ),
        ArchFocus::CacheAndSearch => (
            "Section 6 · Active Stage",
            "Decoder KV Cache & Encoder Search Reuse",
            "Autoregressive decoding caches past (K, V) inside Masked Multi-Head Attention instead of recomputing prefixes. Meanwhile, the standalone Encoder stack powers both Bi-Encoder retrieval and Cross-Encoder reranking.",
            "KV cache: append (k_t, v_t) · Bi/Cross-Encoder",
            "Same Encoder blocks — only pooling and input packing change.",
        ),
    };

    rsx! {
        aside { class: "nb-sheet tf-arch-sheet",
            div { class: "tf-arch-grid",
                div { class: "tf-arch-canvas",
                    svg {
                        class: "tf-arch-svg",
                        view_box: "0 0 430 478",
                        role: "img",
                        "aria-label": "Transformer Encoder-Decoder Architecture highlighting {title}",
                        defs {
                            marker {
                                id: "tf-arr",
                                view_box: "0 0 8 8",
                                ref_x: "6.5",
                                ref_y: "4",
                                marker_width: "5.5",
                                marker_height: "5.5",
                                orient: "auto",
                                path { d: "M 0 1 L 7 4 L 0 7 z", fill: "#5a5866" }
                            }
                            marker {
                                id: "tf-arr-hi",
                                view_box: "0 0 8 8",
                                ref_x: "6.5",
                                ref_y: "4",
                                marker_width: "5.5",
                                marker_height: "5.5",
                                orient: "auto",
                                path { d: "M 0 1 L 7 4 L 0 7 z", fill: "#c25d40" }
                            }
                        }

                        // ===== ENCODER OUTER FRAME (N×) =====
                        g { opacity: op(hi_enc_box || hi_enc_attn || hi_ffn || hi_norm),
                            rect {
                                x: "52", y: "148", width: "136", height: "178", rx: "14",
                                fill: "rgba(244, 240, 231, 0.72)",
                                stroke: if hi_enc_box { "#3f7c66" } else { "#7e7c8a" },
                                stroke_width: if hi_enc_box { "1.8" } else { "1.2" },
                                stroke_dasharray: if hi_enc_box { "" } else { "4 3" }
                            }
                            text {
                                x: "30", y: "242", text_anchor: "middle",
                                font_size: "11.5", font_weight: "700", font_family: "var(--font-mono)",
                                fill: if hi_enc_box { "#2b6350" } else { "#6e6c7a" },
                                "N×"
                            }
                        }

                        // ===== DECODER OUTER FRAME (N×) =====
                        g { opacity: op(hi_dec_box || hi_dec_masked || hi_dec_cross || hi_ffn || hi_norm),
                            rect {
                                x: "234", y: "98", width: "144", height: "228", rx: "14",
                                fill: "rgba(244, 240, 231, 0.72)",
                                stroke: if hi_dec_box { "#3f7c66" } else { "#7e7c8a" },
                                stroke_width: if hi_dec_box { "1.8" } else { "1.2" },
                                stroke_dasharray: if hi_dec_box { "" } else { "4 3" }
                            }
                            text {
                                x: "400", y: "216", text_anchor: "middle",
                                font_size: "11.5", font_weight: "700", font_family: "var(--font-mono)",
                                fill: if hi_dec_box { "#2b6350" } else { "#6e6c7a" },
                                "N×"
                            }
                        }

                        // ===== VERTICAL SPINE & RESIDUAL WIRES =====
                        // Encoder bottom-to-top spine
                        line { x1: "120", y1: "438", x2: "120", y2: "418", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_inputs || hi_emb) }
                        line { x1: "120", y1: "384", x2: "120", y2: "366", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_emb || hi_pe) }
                        line { x1: "120", y1: "346", x2: "120", y2: "308", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_pe || hi_enc_attn) }
                        // Encoder residual around MHA
                        path { d: "M 120 320 L 66 320 L 66 254 L 74 254", fill: "none", stroke: "#7a7886", stroke_width: "1.1", opacity: op(hi_norm || hi_enc_attn) }
                        line { x1: "120", y1: "272", x2: "120", y2: "264", stroke: "#5a5866", stroke_width: "1.2", opacity: op(hi_norm || hi_enc_attn) }
                        line { x1: "120", y1: "242", x2: "120", y2: "226", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_ffn || hi_norm) }
                        // Encoder residual around FFN
                        path { d: "M 120 234 L 66 234 L 66 172 L 74 172", fill: "none", stroke: "#7a7886", stroke_width: "1.1", opacity: op(hi_norm || hi_ffn) }
                        line { x1: "120", y1: "194", x2: "120", y2: "184", stroke: "#5a5866", stroke_width: "1.2", opacity: op(hi_norm || hi_ffn) }

                        // Encoder memory -> Decoder Cross-Attention bridge
                        path {
                            d: "M 120 160 L 120 134 L 210 134 L 210 236 L 264 236 L 264 226",
                            fill: "none",
                            stroke: if hi_dec_cross { "#c25d40" } else { "#5a5866" },
                            stroke_width: if hi_dec_cross { "1.9" } else { "1.3" },
                            marker_end: if hi_dec_cross { "url(#tf-arr-hi)" } else { "url(#tf-arr)" },
                            opacity: op(hi_dec_cross || hi_enc_box)
                        }
                        path {
                            d: "M 210 236 L 296 236 L 296 226",
                            fill: "none",
                            stroke: if hi_dec_cross { "#c25d40" } else { "#5a5866" },
                            stroke_width: if hi_dec_cross { "1.9" } else { "1.3" },
                            marker_end: if hi_dec_cross { "url(#tf-arr-hi)" } else { "url(#tf-arr)" },
                            opacity: op(hi_dec_cross || hi_enc_box)
                        }

                        // Decoder bottom-to-top spine
                        line { x1: "306", y1: "438", x2: "306", y2: "418", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_inputs || hi_emb) }
                        line { x1: "306", y1: "384", x2: "306", y2: "366", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_emb || hi_pe) }
                        line { x1: "306", y1: "346", x2: "306", y2: "312", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_pe || hi_dec_masked) }
                        // Decoder residual around Masked MHA
                        path { d: "M 306 322 L 366 322 L 366 264 L 358 264", fill: "none", stroke: "#7a7886", stroke_width: "1.1", opacity: op(hi_norm || hi_dec_masked) }
                        line { x1: "306", y1: "278", x2: "306", y2: "272", stroke: "#5a5866", stroke_width: "1.2", opacity: op(hi_norm || hi_dec_masked) }
                        line { x1: "306", y1: "252", x2: "306", y2: "226", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_dec_cross || hi_dec_masked) }
                        // Decoder residual around Cross-Attn
                        path { d: "M 306 244 L 366 244 L 366 184 L 358 184", fill: "none", stroke: "#7a7886", stroke_width: "1.1", opacity: op(hi_norm || hi_dec_cross) }
                        line { x1: "306", y1: "194", x2: "306", y2: "190", stroke: "#5a5866", stroke_width: "1.2", opacity: op(hi_norm || hi_dec_cross) }
                        line { x1: "306", y1: "172", x2: "306", y2: "160", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_ffn || hi_norm) }
                        // Decoder residual around FFN
                        path { d: "M 306 166 L 366 166 L 366 116 L 358 116", fill: "none", stroke: "#7a7886", stroke_width: "1.1", opacity: op(hi_norm || hi_ffn) }
                        line { x1: "306", y1: "130", x2: "306", y2: "124", stroke: "#5a5866", stroke_width: "1.2", opacity: op(hi_norm || hi_ffn) }
                        // Decoder -> Linear -> Softmax -> Probs
                        line { x1: "306", y1: "106", x2: "306", y2: "90", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_head) }
                        line { x1: "306", y1: "66", x2: "306", y2: "56", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_head) }
                        line { x1: "306", y1: "34", x2: "306", y2: "24", stroke: "#5a5866", stroke_width: "1.3", marker_end: "url(#tf-arr)", opacity: op(hi_head) }

                        // ===== INPUTS & OUTPUTS (SHIFTED RIGHT) =====
                        g { opacity: op(hi_inputs),
                            rect {
                                x: "72", y: "438", width: "96", height: "24", rx: "8",
                                fill: if hi_inputs { "#f3e7e1" } else { "transparent" },
                                stroke: if hi_inputs { "#d97c60" } else { "transparent" },
                                stroke_width: "1.6"
                            }
                            text { x: "120", y: "454", text_anchor: "middle", font_size: "11.5", font_weight: "700", fill: "#32323d", "Inputs" }

                            rect {
                                x: "246", y: "438", width: "120", height: "34", rx: "8",
                                fill: if hi_inputs { "#f3e7e1" } else { "transparent" },
                                stroke: if hi_inputs { "#d97c60" } else { "transparent" },
                                stroke_width: "1.6"
                            }
                            text { x: "306", y: "453", text_anchor: "middle", font_size: "11.5", font_weight: "700", fill: "#32323d", "Outputs" }
                            text { x: "306", y: "466", text_anchor: "middle", font_size: "9.5", fill: "#5e5d6b", "(shifted right)" }
                        }

                        // ===== INPUT & OUTPUT EMBEDDINGS =====
                        g { opacity: op(hi_emb),
                            rect {
                                x: "72", y: "384", width: "96", height: "32", rx: "8",
                                fill: "#f2ded6", stroke: if hi_emb { "#c25d40" } else { "#b58d7f" }, stroke_width: sw(hi_emb)
                            }
                            text { x: "120", y: "398", text_anchor: "middle", font_size: "10.5", font_weight: "700", fill: "#32323d", "Input" }
                            text { x: "120", y: "410", text_anchor: "middle", font_size: "10.5", font_weight: "600", fill: "#32323d", "Embedding" }

                            rect {
                                x: "258", y: "384", width: "96", height: "32", rx: "8",
                                fill: "#f2ded6", stroke: if hi_emb { "#c25d40" } else { "#b58d7f" }, stroke_width: sw(hi_emb)
                            }
                            text { x: "306", y: "398", text_anchor: "middle", font_size: "10.5", font_weight: "700", fill: "#32323d", "Output" }
                            text { x: "306", y: "410", text_anchor: "middle", font_size: "10.5", font_weight: "600", fill: "#32323d", "Embedding" }
                        }

                        // ===== POSITIONAL ENCODING (⊕ + SINE WAVE) =====
                        g { opacity: op(hi_pe),
                            // Left PE
                            circle { cx: "120", cy: "356", r: "9", fill: "#faf8f3", stroke: if hi_pe { "#2b6350" } else { "#5a5866" }, stroke_width: sw(hi_pe) }
                            text { x: "120", y: "360", text_anchor: "middle", font_size: "12", font_weight: "700", fill: "#32323d", "+" }
                            line { x1: "93", y1: "356", x2: "111", y2: "356", stroke: if hi_pe { "#2b6350" } else { "#5a5866" }, stroke_width: "1.3" }
                            circle { cx: "82", cy: "356", r: "11", fill: "#e1ede7", stroke: if hi_pe { "#2b6350" } else { "#6c9182" }, stroke_width: sw(hi_pe) }
                            path { d: "M 75 356 Q 78.5 348 82 356 T 89 356", fill: "none", stroke: "#2b6350", stroke_width: "1.5" }
                            text { x: "42", y: "353", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#4a4956", "Positional" }
                            text { x: "42", y: "364", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#4a4956", "Encoding" }

                            // Right PE
                            circle { cx: "306", cy: "356", r: "9", fill: "#faf8f3", stroke: if hi_pe { "#2b6350" } else { "#5a5866" }, stroke_width: sw(hi_pe) }
                            text { x: "306", y: "360", text_anchor: "middle", font_size: "12", font_weight: "700", fill: "#32323d", "+" }
                            line { x1: "315", y1: "356", x2: "333", y2: "356", stroke: if hi_pe { "#2b6350" } else { "#5a5866" }, stroke_width: "1.3" }
                            circle { cx: "344", cy: "356", r: "11", fill: "#e1ede7", stroke: if hi_pe { "#2b6350" } else { "#6c9182" }, stroke_width: sw(hi_pe) }
                            path { d: "M 337 356 Q 340.5 348 344 356 T 351 356", fill: "none", stroke: "#2b6350", stroke_width: "1.5" }
                            text { x: "388", y: "353", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#4a4956", "Positional" }
                            text { x: "388", y: "364", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#4a4956", "Encoding" }
                        }

                        // ===== ENCODER BLOCKS =====
                        // Encoder Multi-Head Attention
                        g { opacity: op(hi_enc_attn),
                            rect {
                                x: "74", y: "272", width: "92", height: "34", rx: "8",
                                fill: "#f7ddc8", stroke: if hi_enc_attn { "#c25d40" } else { "#c29b7c" }, stroke_width: sw(hi_enc_attn)
                            }
                            text { x: "120", y: "287", text_anchor: "middle", font_size: "10", font_weight: "700", fill: "#32323d", "Multi-Head" }
                            text { x: "120", y: "299", text_anchor: "middle", font_size: "10", font_weight: "600", fill: "#32323d", "Attention" }
                        }
                        // Encoder Add & Norm 1
                        g { opacity: op(hi_norm),
                            rect {
                                x: "74", y: "244", width: "92", height: "20", rx: "6",
                                fill: "#f5eccd", stroke: if hi_norm { "#a88228" } else { "#bfa96b" }, stroke_width: sw(hi_norm)
                            }
                            text { x: "120", y: "257", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Add & Norm" }
                        }
                        // Encoder Feed Forward
                        g { opacity: op(hi_ffn),
                            rect {
                                x: "74", y: "194", width: "92", height: "30", rx: "8",
                                fill: "#dce8f2", stroke: if hi_ffn { "#3d6b8e" } else { "#8aa5bc" }, stroke_width: sw(hi_ffn)
                            }
                            text { x: "120", y: "207", text_anchor: "middle", font_size: "10", font_weight: "700", fill: "#32323d", "Feed" }
                            text { x: "120", y: "218", text_anchor: "middle", font_size: "10", font_weight: "600", fill: "#32323d", "Forward" }
                        }
                        // Encoder Add & Norm 2
                        g { opacity: op(hi_norm),
                            rect {
                                x: "74", y: "162", width: "92", height: "20", rx: "6",
                                fill: "#f5eccd", stroke: if hi_norm { "#a88228" } else { "#bfa96b" }, stroke_width: sw(hi_norm)
                            }
                            text { x: "120", y: "175", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Add & Norm" }
                        }

                        // ===== DECODER BLOCKS =====
                        // Decoder Masked Multi-Head Attention
                        g { opacity: op(hi_dec_masked),
                            rect {
                                x: "254", y: "278", width: "104", height: "34", rx: "8",
                                fill: "#f7ddc8", stroke: if hi_dec_masked { "#c25d40" } else { "#c29b7c" }, stroke_width: sw(hi_dec_masked)
                            }
                            text { x: "306", y: "291", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Masked Multi-Head" }
                            text { x: "306", y: "303", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#32323d", "Attention" }
                        }
                        // Decoder Add & Norm 1
                        g { opacity: op(hi_norm),
                            rect {
                                x: "254", y: "252", width: "104", height: "19", rx: "6",
                                fill: "#f5eccd", stroke: if hi_norm { "#a88228" } else { "#bfa96b" }, stroke_width: sw(hi_norm)
                            }
                            text { x: "306", y: "265", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Add & Norm" }
                        }
                        // Decoder Cross-Attention
                        g { opacity: op(hi_dec_cross),
                            rect {
                                x: "254", y: "196", width: "104", height: "30", rx: "8",
                                fill: "#f7ddc8", stroke: if hi_dec_cross { "#c25d40" } else { "#c29b7c" }, stroke_width: sw(hi_dec_cross)
                            }
                            text { x: "306", y: "209", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Multi-Head" }
                            text { x: "306", y: "220", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#32323d", "Attention" }
                        }
                        // Decoder Add & Norm 2
                        g { opacity: op(hi_norm),
                            rect {
                                x: "254", y: "172", width: "104", height: "19", rx: "6",
                                fill: "#f5eccd", stroke: if hi_norm { "#a88228" } else { "#bfa96b" }, stroke_width: sw(hi_norm)
                            }
                            text { x: "306", y: "185", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Add & Norm" }
                        }
                        // Decoder Feed Forward
                        g { opacity: op(hi_ffn),
                            rect {
                                x: "254", y: "130", width: "104", height: "28", rx: "8",
                                fill: "#dce8f2", stroke: if hi_ffn { "#3d6b8e" } else { "#8aa5bc" }, stroke_width: sw(hi_ffn)
                            }
                            text { x: "306", y: "143", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Feed" }
                            text { x: "306", y: "153", text_anchor: "middle", font_size: "9.5", font_weight: "600", fill: "#32323d", "Forward" }
                        }
                        // Decoder Add & Norm 3
                        g { opacity: op(hi_norm),
                            rect {
                                x: "254", y: "106", width: "104", height: "19", rx: "6",
                                fill: "#f5eccd", stroke: if hi_norm { "#a88228" } else { "#bfa96b" }, stroke_width: sw(hi_norm)
                            }
                            text { x: "306", y: "119", text_anchor: "middle", font_size: "9.5", font_weight: "700", fill: "#32323d", "Add & Norm" }
                        }

                        // ===== LINEAR + SOFTMAX + OUTPUT PROBABILITIES =====
                        g { opacity: op(hi_head),
                            rect {
                                x: "262", y: "66", width: "88", height: "22", rx: "6",
                                fill: "#e6e0f0", stroke: if hi_head { "#6b5c8c" } else { "#9a8fb2" }, stroke_width: sw(hi_head)
                            }
                            text { x: "306", y: "80", text_anchor: "middle", font_size: "10", font_weight: "700", fill: "#32323d", "Linear" }

                            rect {
                                x: "262", y: "34", width: "88", height: "22", rx: "6",
                                fill: "#dcebe3", stroke: if hi_head { "#2b6350" } else { "#7fa392" }, stroke_width: sw(hi_head)
                            }
                            text { x: "306", y: "48", text_anchor: "middle", font_size: "10", font_weight: "700", fill: "#2b6350", "Softmax" }

                            text { x: "306", y: "14", text_anchor: "middle", font_size: "10.5", font_weight: "700", fill: "#32323d", "Output Probabilities" }
                        }
                    }
                }

                div { class: "tf-arch-panel",
                    span { class: "tf-arch-kicker", "{kicker}" }
                    h3 { class: "tf-arch-title", "{title}" }
                    p { class: "tf-arch-desc", "{summary}" }
                    div { class: "tf-arch-chip", "{shape_chip}" }
                    p { class: "tf-arch-note", "{note}" }
                }
            }
        }
    }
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

/// Live animated ruled-notebook SVG sketch of the hexagonal Rust monolith & bulkhead pools.
/// Packets flow from Incoming Request -> api (Axum) -> domain core -> parallel infra bulkheads.
#[component]
fn HexagonalNotebookSketch() -> Element {
    let mut paused = use_signal(|| false);

    use_effect(move || {
        document::eval(
            r#"
            (function() {
                const root = document.getElementById('hex-anim-visual');
                if (!root || root.dataset.bound === '1') return;
                root.dataset.bound = '1';

                const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
                const pReqApi = root.querySelector('#hex-path-req-api');
                const pApiDom = root.querySelector('#hex-path-api-dom');
                const poolPaths = [
                    root.querySelector('#hex-path-p0'),
                    root.querySelector('#hex-path-p1'),
                    root.querySelector('#hex-path-p2'),
                    root.querySelector('#hex-path-p3'),
                ];
                const pktMain = root.querySelector('#hex-pkt-main');
                const poolPkts = [
                    root.querySelector('#hex-pkt-p0'),
                    root.querySelector('#hex-pkt-p1'),
                    root.querySelector('#hex-pkt-p2'),
                    root.querySelector('#hex-pkt-p3'),
                ];
                const stageEl = root.querySelector('#hex-stage-lbl');
                const nReq = root.querySelector('#hex-n-req');
                const nApi = root.querySelector('#hex-n-api');
                const nDom = root.querySelector('#hex-n-dom');
                const nPools = [
                    root.querySelector('#hex-n-p0'),
                    root.querySelector('#hex-n-p1'),
                    root.querySelector('#hex-n-p2'),
                    root.querySelector('#hex-n-p3'),
                ];

                if (!pReqApi || !pApiDom || !pktMain) return;
                const lReqApi = pReqApi.getTotalLength();
                const lApiDom = pApiDom.getTotalLength();
                const lPools = poolPaths.map((p) => (p ? p.getTotalLength() : 0));
                const cycleMs = 5600;

                const place = (el, path, len, t, visible) => {
                    if (!el || !path || len === 0) return;
                    if (!visible) {
                        el.setAttribute('opacity', '0');
                        return;
                    }
                    const clamped = Math.max(0, Math.min(1, t));
                    const pt = path.getPointAtLength(clamped * len);
                    el.setAttribute('transform', `translate(${pt.x.toFixed(1)} ${pt.y.toFixed(1)})`);
                    el.setAttribute('opacity', '1');
                };

                const render = (p) => {
                    [nReq, nApi, nDom, ...nPools].forEach((n) => {
                        if (!n) return;
                        n.classList.remove('is-active', 'is-active-warm', 'is-active-lavender');
                    });

                    if (p < 0.16) {
                        // Incoming -> api
                        const t = p / 0.16;
                        place(pktMain, pReqApi, lReqApi, t, true);
                        poolPkts.forEach((pk) => pk && pk.setAttribute('opacity', '0'));
                        if (nReq) nReq.classList.add('is-active-warm');
                        if (t > 0.72 && nApi) nApi.classList.add('is-active');
                        if (stageEl) stageEl.textContent = '1. Request enters Axum (api)';
                    } else if (p < 0.34) {
                        // api -> domain
                        const t = (p - 0.16) / 0.18;
                        place(pktMain, pApiDom, lApiDom, t, true);
                        poolPkts.forEach((pk) => pk && pk.setAttribute('opacity', '0'));
                        if (nApi) nApi.classList.add('is-active');
                        if (t > 0.6 && nDom) nDom.classList.add('is-active');
                        if (stageEl) stageEl.textContent = '2. Typed DTO → domain ports';
                    } else if (p < 0.68) {
                        // domain fans out concurrently to all 4 bulkhead pools
                        const t = (p - 0.34) / 0.34;
                        pktMain.setAttribute('opacity', '0');
                        if (nDom) nDom.classList.add('is-active');
                        poolPkts.forEach((pk, i) => {
                            const localT = Math.max(0, Math.min(1, (t - i * 0.05) / 0.85));
                            place(pk, poolPaths[i], lPools[i], localT, true);
                            if (localT > 0.65 && nPools[i]) nPools[i].classList.add('is-active-lavender');
                        });
                        if (stageEl) stageEl.textContent = '3. Isolated bulkhead fan-out (in-process)';
                    } else if (p < 0.90) {
                        // Bulkheads return typed structs inward to domain
                        const t = (p - 0.68) / 0.22;
                        pktMain.setAttribute('opacity', '0');
                        if (nDom) nDom.classList.add('is-active');
                        poolPkts.forEach((pk, i) => {
                            place(pk, poolPaths[i], lPools[i], 1 - t, true);
                            if (nPools[i] && t < 0.45) nPools[i].classList.add('is-active-lavender');
                        });
                        if (stageEl) stageEl.textContent = '4. Results merge deterministically';
                    } else {
                        // domain -> api response
                        const t = (p - 0.90) / 0.10;
                        place(pktMain, pApiDom, lApiDom, 1 - t, true);
                        poolPkts.forEach((pk) => pk && pk.setAttribute('opacity', '0'));
                        if (nApi) nApi.classList.add('is-active');
                        if (stageEl) stageEl.textContent = '5. Zero internal HTTP hops → response';
                    }
                };

                if (reduced) {
                    render(0.55);
                    return;
                }

                let inView = true;
                let elapsed = 0;
                let lastTs = 0;
                const step = (ts) => {
                    if (!document.body.contains(root)) return;
                    if (!lastTs) lastTs = ts;
                    const dt = Math.min(64, ts - lastTs);
                    lastTs = ts;
                    if (root.dataset.paused !== '1' && inView) {
                        elapsed = (elapsed + dt) % cycleMs;
                        render(elapsed / cycleMs);
                    }
                    requestAnimationFrame(step);
                };

                if ('IntersectionObserver' in window) {
                    const io = new IntersectionObserver((entries) => {
                        entries.forEach((e) => { inView = e.isIntersecting; });
                    }, { threshold: 0.1 });
                    io.observe(root);
                }

                render(0.18);
                requestAnimationFrame(step);
            })();
            "#,
        );
    });

    use_effect(move || {
        let p = if paused() { "1" } else { "0" };
        let js = format!(
            "const r = document.getElementById('hex-anim-visual'); if (r) r.dataset.paused = '{p}';"
        );
        document::eval(&js);
    });

    rsx! {
        div { id: "hex-anim-visual", class: "nb-sheet anim-race-sheet",
            div { class: "nb-sheet-head",
                div { class: "anim-flow-badge-row",
                    span { class: "nb-stamp", "Live Hexagonal Architecture Flow" }
                    span { id: "hex-stage-lbl", class: "anim-stat-chip is-hit", "1. Request enters Axum (api)" }
                }
                button {
                    class: "anim-ctrl-btn",
                    r#type: "button",
                    onclick: move |_| paused.toggle(),
                    if paused() { "▶ Play" } else { "❚❚ Pause" }
                }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 296",
                fill: "none",
                role: "img",
                "aria-label": "Animated notebook sketch showing Incoming Request flowing into Axum HTTP api layer, calling the hexagonal domain core, fanning out concurrently across four isolated infra bulkhead adapter pools, and returning inward",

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
                g { id: "hex-n-req", class: "anim-node",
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
                }

                // Arrow: Request -> api
                path {
                    id: "hex-path-req-api",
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
                g { id: "hex-n-api", class: "anim-node",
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
                }

                // Arrow: api -> domain
                path {
                    id: "hex-path-api-dom",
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
                g { id: "hex-n-dom", class: "anim-node",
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
                }

                // Bidirectional paths (domain -> bulkheads for animation; arrowheads point inward showing dependency direction!)
                path { id: "hex-path-p0", d: "M 449 98 C 464 78, 472 58, 488 56", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 455 97 L 448 99 L 449 92", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                path { id: "hex-path-p1", d: "M 455 126 C 466 118, 474 110, 488 108", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 462 126 L 454 127 L 457 120", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                path { id: "hex-path-p2", d: "M 455 144 C 466 152, 474 160, 488 162", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 457 150 L 454 143 L 462 144", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                path { id: "hex-path-p3", d: "M 449 172 C 464 192, 472 212, 488 214", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 449 179 L 448 171 L 455 173", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                // 4. INFRA Bulkhead Pools
                g { id: "hex-n-p0", class: "anim-node",
                    rect { x: "490", y: "32", width: "126", height: "44", rx: "11", fill: "#eae6f2", stroke: "#7b7296", stroke_width: "1.4" }
                    text { x: "553", y: "51", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Recall Fan-Out" }
                    text { x: "553", y: "66", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Order-preserving" }
                }

                g { id: "hex-n-p1", class: "anim-node",
                    rect { x: "490", y: "85", width: "126", height: "44", rx: "11", fill: "#f2e8cd", stroke: "#b99c55", stroke_width: "1.4" }
                    text { x: "553", y: "104", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Metadata Pool" }
                    text { x: "553", y: "119", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Bulk HMGET lane" }
                }

                g { id: "hex-n-p2", class: "anim-node",
                    rect { x: "490", y: "138", width: "126", height: "44", rx: "11", fill: "#e1ede7", stroke: "#3f7c66", stroke_width: "1.4" }
                    text { x: "553", y: "157", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "LTR + ONNX Pool" }
                    text { x: "553", y: "172", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "spawn_blocking" }
                }

                g { id: "hex-n-p3", class: "anim-node",
                    rect { x: "490", y: "191", width: "126", height: "44", rx: "11", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1.4" }
                    text { x: "553", y: "210", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Rerank Cache Pool" }
                    text { x: "553", y: "225", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Async write-back" }
                }

                // Moving packets
                g { id: "hex-pkt-main", transform: "translate(120 135)",
                    circle { r: "5.2", fill: "#3f7c66" }
                    circle { r: "2.2", fill: "#ffffff" }
                }
                g { id: "hex-pkt-p0", opacity: "0",
                    circle { r: "4.4", fill: "#7b7296" }
                    circle { r: "1.8", fill: "#ffffff" }
                }
                g { id: "hex-pkt-p1", opacity: "0",
                    circle { r: "4.4", fill: "#b99c55" }
                    circle { r: "1.8", fill: "#ffffff" }
                }
                g { id: "hex-pkt-p2", opacity: "0",
                    circle { r: "4.4", fill: "#3f7c66" }
                    circle { r: "1.8", fill: "#ffffff" }
                }
                g { id: "hex-pkt-p3", opacity: "0",
                    circle { r: "4.4", fill: "#d97c60" }
                    circle { r: "1.8", fill: "#ffffff" }
                }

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

/// Live animated ruled-notebook SVG sketch of GPU reranker async write-back caching.
/// Alternates cache-hit bypass packets and cache-miss GPU + fire-and-forget async write-back packets.
#[component]
fn AsyncCacheNotebookSketch() -> Element {
    let mut paused = use_signal(|| false);

    use_effect(move || {
        document::eval(
            r#"
            (function() {
                const root = document.getElementById('cache-anim-visual');
                if (!root || root.dataset.bound === '1') return;
                root.dataset.bound = '1';

                const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
                const pRead = root.querySelector('#ac-p-read');
                const pHit = root.querySelector('#ac-p-hit');
                const pMissIn = root.querySelector('#ac-p-miss-in');
                const pMissOut = root.querySelector('#ac-p-miss-out');
                const pAsyncDown = root.querySelector('#ac-p-async-down');
                const pBg1 = root.querySelector('#ac-p-bg1');
                const pBg2 = root.querySelector('#ac-p-bg2');

                const pktFast = root.querySelector('#ac-pkt-fast');
                const pktBg = root.querySelector('#ac-pkt-bg');
                const hitEl = root.querySelector('#ac-hits');
                const missEl = root.querySelector('#ac-misses');
                const bgEl = root.querySelector('#ac-flushed');

                const nGpu = root.querySelector('#ac-n-gpu');
                const nResp = root.querySelector('#ac-n-resp');
                const nQueue = root.querySelector('#ac-n-queue');
                const nRedis = root.querySelector('#ac-n-redis');

                if (!pRead || !pHit || !pMissIn || !pMissOut || !pAsyncDown || !pktFast || !pktBg) return;

                const lRead = pRead.getTotalLength();
                const lHit = pHit.getTotalLength();
                const lMissIn = pMissIn.getTotalLength();
                const lMissOut = pMissOut.getTotalLength();
                const lDown = pAsyncDown.getTotalLength();
                const lBg1 = pBg1 ? pBg1.getTotalLength() : 0;
                const lBg2 = pBg2 ? pBg2.getTotalLength() : 0;

                const place = (el, path, len, t, fill) => {
                    if (!el || !path || len === 0) return;
                    const c = Math.max(0, Math.min(1, t));
                    const pt = path.getPointAtLength(c * len);
                    el.setAttribute('transform', `translate(${pt.x.toFixed(1)} ${pt.y.toFixed(1)})`);
                    el.setAttribute('opacity', '1');
                    const dot = el.querySelector('circle');
                    if (dot && fill) dot.setAttribute('fill', fill);
                };

                let hits = 0;
                let misses = 0;
                let flushed = 0;
                let reqCount = 0;
                let bgActive = false;
                let bgProgress = 0;
                let reqProgress = 0;
                let isMissReq = false;
                let countedThisReq = false;
                let spawnedBgThisReq = false;

                const renderCounters = () => {
                    if (hitEl) hitEl.textContent = `Hits: ${hits}`;
                    if (missEl) missEl.textContent = `GPU Misses: ${misses}`;
                    if (bgEl) bgEl.textContent = `Async Writes: ${flushed}`;
                };

                if (reduced) {
                    place(pktFast, pHit, lHit, 0.5, '#3f7c66');
                    place(pktBg, pBg2, lBg2, 0.5, '#7b7296');
                    hits = 3; misses = 1; flushed = 1;
                    renderCounters();
                    return;
                }

                let inView = true;
                let lastTs = 0;
                const step = (ts) => {
                    if (!document.body.contains(root)) return;
                    if (!lastTs) lastTs = ts;
                    const dt = Math.min(64, ts - lastTs);
                    lastTs = ts;

                    if (root.dataset.paused !== '1' && inView) {
                        // Critical path cycle: every 4th request is a cache miss (realistic 75% hit rate)
                        const reqDur = isMissReq ? 2400 : 1450;
                        reqProgress += dt / reqDur;
                        if (reqProgress >= 1) {
                            reqProgress = 0;
                            reqCount += 1;
                            isMissReq = (reqCount % 4 === 2);
                            countedThisReq = false;
                            spawnedBgThisReq = false;
                        }

                        if (nGpu) nGpu.classList.remove('is-active-warm');
                        if (nResp) nResp.classList.remove('is-active');

                        if (reqProgress < 0.25) {
                            place(pktFast, pRead, lRead, reqProgress / 0.25, '#3f7c66');
                        } else if (!isMissReq) {
                            const t = (reqProgress - 0.25) / 0.75;
                            place(pktFast, pHit, lHit, t, '#3f7c66');
                            if (t > 0.78 && nResp) nResp.classList.add('is-active');
                            if (t > 0.85 && !countedThisReq) {
                                countedThisReq = true;
                                hits += 1;
                                renderCounters();
                            }
                        } else {
                            if (reqProgress < 0.5) {
                                place(pktFast, pMissIn, lMissIn, (reqProgress - 0.25) / 0.25, '#d97c60');
                                if (nGpu) nGpu.classList.add('is-active-warm');
                            } else {
                                const t = (reqProgress - 0.5) / 0.5;
                                place(pktFast, pMissOut, lMissOut, t, '#d97c60');
                                if (nGpu && t < 0.3) nGpu.classList.add('is-active-warm');
                                if (t > 0.7 && nResp) nResp.classList.add('is-active');
                                if (!spawnedBgThisReq) {
                                    spawnedBgThisReq = true;
                                    bgActive = true;
                                    bgProgress = 0;
                                }
                                if (t > 0.82 && !countedThisReq) {
                                    countedThisReq = true;
                                    misses += 1;
                                    renderCounters();
                                }
                            }
                        }

                        // Background async write-back lane runs independently
                        if (nQueue) nQueue.classList.remove('is-active-lavender');
                        if (nRedis) nRedis.classList.remove('is-active');
                        if (bgActive) {
                            bgProgress += dt / 3200;
                            if (bgProgress < 0.32) {
                                place(pktBg, pAsyncDown, lDown, bgProgress / 0.32, '#7b7296');
                                if (bgProgress > 0.24 && nQueue) nQueue.classList.add('is-active-lavender');
                            } else if (bgProgress < 0.65) {
                                place(pktBg, pBg1, lBg1, (bgProgress - 0.32) / 0.33, '#7b7296');
                                if (nQueue && bgProgress < 0.45) nQueue.classList.add('is-active-lavender');
                            } else if (bgProgress < 1) {
                                place(pktBg, pBg2, lBg2, (bgProgress - 0.65) / 0.35, '#7b7296');
                                if (bgProgress > 0.82 && nRedis) nRedis.classList.add('is-active');
                            } else {
                                bgActive = false;
                                pktBg.setAttribute('opacity', '0');
                                flushed += 1;
                                renderCounters();
                            }
                        }
                    }
                    requestAnimationFrame(step);
                };

                if ('IntersectionObserver' in window) {
                    const io = new IntersectionObserver((entries) => {
                        entries.forEach((e) => { inView = e.isIntersecting; });
                    }, { threshold: 0.1 });
                    io.observe(root);
                }

                renderCounters();
                requestAnimationFrame(step);
            })();
            "#,
        );
    });

    use_effect(move || {
        let p = if paused() { "1" } else { "0" };
        let js = format!(
            "const r = document.getElementById('cache-anim-visual'); if (r) r.dataset.paused = '{p}';"
        );
        document::eval(&js);
    });

    rsx! {
        div { id: "cache-anim-visual", class: "nb-sheet anim-race-sheet",
            div { class: "nb-sheet-head",
                div { class: "anim-flow-badge-row",
                    span { class: "nb-stamp", "Live Async Write-Back Cache" }
                    span { id: "ac-hits", class: "anim-stat-chip is-hit", "Hits: 0" }
                    span { id: "ac-misses", class: "anim-stat-chip is-miss", "GPU Misses: 0" }
                    span { id: "ac-flushed", class: "anim-stat-chip is-async", "Async Writes: 0" }
                }
                button {
                    class: "anim-ctrl-btn",
                    r#type: "button",
                    onclick: move |_| paused.toggle(),
                    if paused() { "▶ Play" } else { "❚❚ Pause" }
                }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 296",
                fill: "none",
                role: "img",
                "aria-label": "Animated notebook sketch showing cache hits bypassing the GPU reranker directly to ordered response, while cache misses hit the GPU and fire off an independent async write-back packet to Redis",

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
                text { x: "83", y: "64", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Early Cache" }
                text { x: "83", y: "80", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Read" }
                text { x: "83", y: "100", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Overlaps recall" }

                // Arrow 1 -> 2
                path { id: "ac-p-read", d: "M 140 79 H 164", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round" }
                path { d: "M 159 74 L 166 79 L 159 84", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }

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
                text { x: "229", y: "64", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Hash Freshness" }
                text { x: "229", y: "80", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Check" }
                text { x: "229", y: "100", text_anchor: "middle", fill: "#7c6222", font_family: "var(--font-mono)", font_size: "8.5", "Override → XXH3" }

                // Hit bypass curved path
                path { id: "ac-p-hit", d: "M 290 58 C 343 32, 433 32, 494 58", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round" }
                path { d: "M 487 52 L 495 58 L 487 62", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }
                rect { x: "340", y: "28", width: "104", height: "18", rx: "9", fill: "#e1ede7" }
                text { x: "392", y: "40", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "8.5", font_weight: "700", "HITS BYPASS GPU" }

                // Misses arrow -> GPU Reranker
                path { id: "ac-p-miss-in", d: "M 290 93 H 326", stroke: "#d97c60", stroke_width: "2", stroke_linecap: "round" }
                path { d: "M 321 88 L 328 93 L 321 98", stroke: "#d97c60", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }
                text { x: "308", y: "85", text_anchor: "middle", fill: "#b44a2f", font_family: "var(--font-mono)", font_size: "8", font_weight: "700", "miss" }

                // Box 3: GPU Reranker
                g { id: "ac-n-gpu", class: "anim-node",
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
                    text { x: "394", y: "86", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "GPU Reranker" }
                    text { x: "394", y: "104", text_anchor: "middle", fill: "#a95138", font_family: "var(--font-mono)", font_size: "8.3", "Misses only · lean logs" }
                }

                // Arrow GPU -> Ordered Response
                path { id: "ac-p-miss-out", d: "M 458 93 H 494", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round" }
                path { d: "M 489 88 L 496 93 L 489 98", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }

                // Box 4: Ordered Response
                g { id: "ac-n-resp", class: "anim-node",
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
                    text { x: "555", y: "70", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Ordered" }
                    text { x: "555", y: "86", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Response" }
                    text { x: "555", y: "104", text_anchor: "middle", fill: "#3f7c66", font_family: "var(--font-mono)", font_size: "8.5", "Zero write wait" }
                }

                // Fire-and-forget dashed arrow down to Background Writer
                path { id: "ac-p-async-down", d: "M 394 124 V 166 H 114 V 188", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round", fill: "none" }
                path { d: "M 109 183 L 114 190 L 119 183", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }
                rect { x: "402", y: "138", width: "114", height: "18", rx: "9", fill: "#eae6f2" }
                text { x: "459", y: "150", text_anchor: "middle", fill: "#5b5276", font_family: "var(--font-mono)", font_size: "8.2", font_weight: "700", "async fire & forget" }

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
                text { x: "142", y: "173.5", text_anchor: "middle", fill: "#5b5276", font_family: "var(--font-mono)", font_size: "9", font_weight: "700", "BACKGROUND · ASYNC WRITE-BACK" }

                g { id: "ac-n-queue", class: "anim-node",
                    rect { x: "32", y: "190", width: "164", height: "48", rx: "11", fill: "#faf8f3", stroke: "#7b7296", stroke_width: "1.4" }
                    text { x: "114", y: "211", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Bounded Batch Queue" }
                    text { x: "114", y: "227", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.3", "Coalesced pipelined writes" }
                }

                path { id: "ac-p-bg1", d: "M 196 214 H 230", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 225 209 L 232 214 L 225 219", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                rect { x: "234", y: "190", width: "174", height: "48", rx: "11", fill: "#f2e8cd", stroke: "#b99c55", stroke_width: "1.4" }
                text { x: "321", y: "211", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Memory Watermark Gate" }
                text { x: "321", y: "227", text_anchor: "middle", fill: "#7c6222", font_family: "var(--font-mono)", font_size: "8.3", "Pauses under pressure" }

                path { id: "ac-p-bg2", d: "M 408 214 H 442", stroke: "#7b7296", stroke_width: "1.8", stroke_dasharray: "4 3", stroke_linecap: "round" }
                path { d: "M 437 209 L 444 214 L 437 219", stroke: "#7b7296", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round" }

                g { id: "ac-n-redis", class: "anim-node",
                    rect { x: "446", y: "190", width: "164", height: "48", rx: "11", fill: "#faf8f3", stroke: "#3f7c66", stroke_width: "1.4" }
                    text { x: "528", y: "211", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "Redis Cache Store" }
                    text { x: "528", y: "227", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "8.3", "HSET + jittered EXPIRE NX" }
                }

                // Animated packets
                g { id: "ac-pkt-fast", transform: "translate(140 79)",
                    circle { r: "5", fill: "#3f7c66" }
                    circle { r: "2", fill: "#ffffff" }
                }
                g { id: "ac-pkt-bg", opacity: "0",
                    circle { r: "4.6", fill: "#7b7296" }
                    circle { r: "1.9", fill: "#ffffff" }
                }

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

/// Live animated ruled-notebook SVG sketch of ONNX Runtime session pooling & non-blocking Tokio scheduling.
/// Shows staggered requests crossing the spawn_blocking bridge into 3 single-threaded ONNX sessions concurrently.
#[component]
fn OnnxPoolNotebookSketch() -> Element {
    let mut paused = use_signal(|| false);

    use_effect(move || {
        document::eval(
            r#"
            (function() {
                const root = document.getElementById('onnx-anim-visual');
                if (!root || root.dataset.bound === '1') return;
                root.dataset.bound = '1';

                const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
                const pFeat = root.querySelector('#ox-p-feat');
                const pBridge = root.querySelector('#ox-p-bridge');
                const pOuts = [
                    root.querySelector('#ox-p-out0'),
                    root.querySelector('#ox-p-out1'),
                    root.querySelector('#ox-p-out2'),
                ];
                const nSess = [
                    root.querySelector('#ox-n-s0'),
                    root.querySelector('#ox-n-s1'),
                    root.querySelector('#ox-n-s2'),
                ];
                const nOut = root.querySelector('#ox-n-out');
                const pkts = [
                    root.querySelector('#ox-pkt-0'),
                    root.querySelector('#ox-pkt-1'),
                    root.querySelector('#ox-pkt-2'),
                ];
                const countEl = root.querySelector('#ox-scored');

                if (!pFeat || !pBridge) return;
                const lFeat = pFeat.getTotalLength();
                const lBridge = pBridge.getTotalLength();
                const lOuts = pOuts.map((p) => (p ? p.getTotalLength() : 0));

                const place = (el, path, len, t, fill) => {
                    if (!el || !path || len === 0) return;
                    const c = Math.max(0, Math.min(1, t));
                    const pt = path.getPointAtLength(c * len);
                    el.setAttribute('transform', `translate(${pt.x.toFixed(1)} ${pt.y.toFixed(1)})`);
                    el.setAttribute('opacity', '1');
                    const dot = el.querySelector('circle');
                    if (dot && fill) dot.setAttribute('fill', fill);
                };

                let scored = 0;
                const dur = 3400;
                const lanes = [
                    { t: 0.0, counted: false },
                    { t: 0.33, counted: false },
                    { t: 0.66, counted: false },
                ];

                if (reduced) {
                    pkts.forEach((pk, i) => place(pk, pOuts[i], lOuts[i], 0.45, '#3f7c66'));
                    nSess.forEach((n) => n && n.classList.add('is-active-lavender'));
                    if (countEl) countEl.textContent = 'Scored: 12';
                    return;
                }

                let inView = true;
                let lastTs = 0;
                const step = (ts) => {
                    if (!document.body.contains(root)) return;
                    if (!lastTs) lastTs = ts;
                    const dt = Math.min(64, ts - lastTs);
                    lastTs = ts;

                    if (root.dataset.paused !== '1' && inView) {
                        nSess.forEach((n) => n && n.classList.remove('is-active-lavender'));
                        if (nOut) nOut.classList.remove('is-active');

                        lanes.forEach((lane, i) => {
                            lane.t += dt / dur;
                            if (lane.t >= 1) {
                                lane.t -= 1;
                                lane.counted = false;
                            }
                            const p = lane.t;
                            if (p < 0.25) {
                                place(pkts[i], pFeat, lFeat, p / 0.25, '#3f7c66');
                            } else if (p < 0.50) {
                                place(pkts[i], pBridge, lBridge, (p - 0.25) / 0.25, '#d97c60');
                            } else if (p < 0.72) {
                                pkts[i].setAttribute('opacity', '0');
                                if (nSess[i]) nSess[i].classList.add('is-active-lavender');
                            } else {
                                const tOut = (p - 0.72) / 0.28;
                                place(pkts[i], pOuts[i], lOuts[i], tOut, '#3f7c66');
                                if (tOut > 0.72 && nOut) nOut.classList.add('is-active');
                                if (tOut > 0.85 && !lane.counted) {
                                    lane.counted = true;
                                    scored += 1;
                                    if (countEl) countEl.textContent = `Scored: ${scored}`;
                                }
                            }
                        });
                    }
                    requestAnimationFrame(step);
                };

                if ('IntersectionObserver' in window) {
                    const io = new IntersectionObserver((entries) => {
                        entries.forEach((e) => { inView = e.isIntersecting; });
                    }, { threshold: 0.1 });
                    io.observe(root);
                }

                requestAnimationFrame(step);
            })();
            "#,
        );
    });

    use_effect(move || {
        let p = if paused() { "1" } else { "0" };
        let js = format!(
            "const r = document.getElementById('onnx-anim-visual'); if (r) r.dataset.paused = '{p}';"
        );
        document::eval(&js);
    });

    rsx! {
        div { id: "onnx-anim-visual", class: "nb-sheet anim-race-sheet",
            div { class: "nb-sheet-head",
                div { class: "anim-flow-badge-row",
                    span { class: "nb-stamp", "Live ONNX Session Pool" }
                    span { id: "ox-scored", class: "anim-stat-chip is-hit", "Scored: 0" }
                    span { class: "anim-stat-chip is-async", "3 concurrent sessions" }
                }
                button {
                    class: "anim-ctrl-btn",
                    r#type: "button",
                    onclick: move |_| paused.toggle(),
                    if paused() { "▶ Play" } else { "❚❚ Pause" }
                }
            }
            svg {
                class: "nb-sketch-svg",
                view_box: "0 0 640 296",
                fill: "none",
                role: "img",
                "aria-label": "Animated notebook sketch separating Tokio async I/O workers assembling flat Vec<f32> features and acquiring an admission semaphore from a dedicated CPU blocking pool of single-threaded ONNX Runtime sessions scoring concurrently",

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
                rect { x: "26", y: "8", width: "174", height: "20", rx: "10", fill: "#e1ede7", stroke: "rgba(63, 124, 102, 0.3)" }
                text { x: "113", y: "21.5", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "9", font_weight: "700", "ASYNC I/O WORKERS (TOKIO)" }

                rect { x: "30", y: "46", width: "198", height: "58", rx: "12", fill: "#faf8f3", stroke: "#32323d", stroke_width: "1.5" }
                text { x: "129", y: "69", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Feature Assembly" }
                text { x: "129", y: "88", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.5", "Flat Vec<f32> · zero DataFrames" }

                path { id: "ox-p-feat", d: "M 129 104 V 130", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round" }
                path { d: "M 124 125 L 129 132 L 134 125", stroke: "#3f7c66", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }

                rect { x: "30", y: "134", width: "198", height: "56", rx: "12", fill: "#f2e8cd", stroke: "#b99c55", stroke_width: "1.5" }
                text { x: "129", y: "157", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Admission Semaphore" }
                text { x: "129", y: "175", text_anchor: "middle", fill: "#7c6222", font_family: "var(--font-mono)", font_size: "8.5", "Bounded permits · fair queueing" }

                text { x: "129", y: "218", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-mono)", font_size: "8.3", font_weight: "700", "Network & Redis I/O stay unblocked" }
                text { x: "129", y: "234", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-sans)", font_size: "9.5", "No Mutex<Session> on async threads" }

                // Bridge arrow: spawn_blocking
                path { id: "ox-p-bridge", d: "M 228 162 H 316", stroke: "#d97c60", stroke_width: "2.2", stroke_linecap: "round" }
                path { d: "M 310 157 L 318 162 L 310 167", stroke: "#d97c60", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round" }
                rect { x: "236", y: "136", width: "90", height: "20", rx: "10", fill: "#f3e7e1", stroke: "#d97c60", stroke_width: "1" }
                text { x: "281", y: "149", text_anchor: "middle", fill: "#a95138", font_family: "var(--font-mono)", font_size: "8.2", font_weight: "700", "spawn_blocking" }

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
                rect { x: "336", y: "8", width: "244", height: "20", rx: "10", fill: "#eae6f2", stroke: "rgba(123, 114, 150, 0.3)" }
                text { x: "458", y: "21.5", text_anchor: "middle", fill: "#5b5276", font_family: "var(--font-mono)", font_size: "9", font_weight: "700", "DEDICATED CPU POOL · ONNX RUNTIME" }

                rect { x: "336", y: "40", width: "278", height: "28", rx: "10", fill: "#faf8f3", stroke: "rgba(50, 50, 61, 0.12)" }
                text { x: "475", y: "57.5", text_anchor: "middle", fill: "#5b5276", font_family: "var(--font-mono)", font_size: "8.2", font_weight: "700", "A/B Branch Selector · [Model A | Model B]" }

                // 3 Pooled ONNX Sessions
                g { id: "ox-n-s0", class: "anim-node",
                    rect { x: "340", y: "82", width: "128", height: "44", rx: "11", fill: "#faf8f3", stroke: "#7b7296", stroke_width: "1.4" }
                    text { x: "404", y: "101", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "ONNX Session #1" }
                    text { x: "404", y: "116", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.1", "1 intra · 1 inter thread" }
                }

                g { id: "ox-n-s1", class: "anim-node",
                    rect { x: "340", y: "136", width: "128", height: "44", rx: "11", fill: "#faf8f3", stroke: "#7b7296", stroke_width: "1.4" }
                    text { x: "404", y: "155", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "ONNX Session #2" }
                    text { x: "404", y: "170", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.1", "1 intra · 1 inter thread" }
                }

                g { id: "ox-n-s2", class: "anim-node",
                    rect { x: "340", y: "190", width: "128", height: "44", rx: "11", fill: "#faf8f3", stroke: "#7b7296", stroke_width: "1.4" }
                    text { x: "404", y: "209", text_anchor: "middle", fill: "#32323d", font_family: "var(--font-display)", font_size: "10.5", font_weight: "700", "ONNX Session #N" }
                    text { x: "404", y: "224", text_anchor: "middle", fill: "#5e5d6b", font_family: "var(--font-mono)", font_size: "8.1", "Sized to CPU cores" }
                }

                // Curves converging into Ranked Scores
                path { id: "ox-p-out0", d: "M 468 104 C 482 106, 488 128, 502 144", stroke: "#3f7c66", stroke_width: "1.7", stroke_linecap: "round" }
                path { id: "ox-p-out1", d: "M 468 158 H 502", stroke: "#3f7c66", stroke_width: "1.7", stroke_linecap: "round" }
                path { id: "ox-p-out2", d: "M 468 212 C 482 210, 488 188, 502 172", stroke: "#3f7c66", stroke_width: "1.7", stroke_linecap: "round" }

                g { id: "ox-n-out", class: "anim-node",
                    rect { x: "504", y: "122", width: "108", height: "72", rx: "13", fill: "#e1ede7", stroke: "#3f7c66", stroke_width: "1.8" }
                    text { x: "558", y: "150", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Ranked" }
                    text { x: "558", y: "166", text_anchor: "middle", fill: "#2c6350", font_family: "var(--font-display)", font_size: "11", font_weight: "700", "Scores" }
                    text { x: "558", y: "183", text_anchor: "middle", fill: "#3f7c66", font_family: "var(--font-mono)", font_size: "8.2", "Predictable tail" }
                }

                // Animated request packets (3 concurrent staggered waves)
                g { id: "ox-pkt-0", opacity: "0", circle { r: "4.6", fill: "#3f7c66" } circle { r: "1.9", fill: "#ffffff" } }
                g { id: "ox-pkt-1", opacity: "0", circle { r: "4.6", fill: "#d97c60" } circle { r: "1.9", fill: "#ffffff" } }
                g { id: "ox-pkt-2", opacity: "0", circle { r: "4.6", fill: "#7b7296" } circle { r: "1.9", fill: "#ffffff" } }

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

/// Inline prose segments parsed from lightweight markdown (`code`, `**bold**`, `*italic*`, and `[label](url)`).
enum InlineSeg<'a> {
    Text(&'a str),
    Code(&'a str),
    Bold(&'a str),
    Italic(&'a str),
    Link(&'a str, &'a str),
}

fn parse_inline(mut input: &str) -> Vec<InlineSeg<'_>> {
    let mut out = Vec::new();
    while !input.is_empty() {
        let next_pos = [input.find('`'), input.find('['), input.find('*')]
            .into_iter()
            .flatten()
            .min();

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
        } else if input.starts_with("**") {
            if let Some(end) = input[2..].find("**") {
                if end > 0 {
                    out.push(InlineSeg::Bold(&input[2..2 + end]));
                    input = &input[4 + end..];
                    continue;
                }
            }
            out.push(InlineSeg::Text("**"));
            input = &input[2..];
        } else if input.starts_with('*') {
            let rest = &input[1..];
            let starts_non_ws = rest.chars().next().is_some_and(|c| !c.is_whitespace());
            if starts_non_ws {
                if let Some(end) = rest.find('*') {
                    let inner = &rest[..end];
                    let ends_non_ws = inner.chars().last().is_some_and(|c| !c.is_whitespace());
                    if end > 0 && ends_non_ws {
                        out.push(InlineSeg::Italic(inner));
                        input = &rest[end + 1..];
                        continue;
                    }
                }
            }
            out.push(InlineSeg::Text("*"));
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
                InlineSeg::Bold(b) => rsx! {
                    strong { key: "ib-{i}", class: "inline-bold", "{b}" }
                },
                InlineSeg::Italic(em_txt) => rsx! {
                    em { key: "ie-{i}", "{em_txt}" }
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

/// Lightweight zero-dependency Python syntax highlighter for WASM code blocks.
fn highlight_python(code: &str) -> Vec<(Option<&'static str>, String)> {
    const KEYWORDS: &[&str] = &[
        "import", "from", "as", "def", "class", "return", "for", "in", "if", "elif", "else",
        "with", "assert", "raise", "not", "and", "or", "is", "None", "True", "False", "super",
        "self", "break", "continue", "pass", "while", "lambda", "yield", "try", "except",
        "finally",
    ];
    const BUILTINS: &[&str] = &[
        "range", "len", "max", "min", "sum", "map", "enumerate", "zip", "print", "round", "tuple",
        "float", "int", "list", "dict", "set", "bool", "str", "abs", "torch", "nn", "F", "math",
    ];

    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut tokens: Vec<(Option<&'static str>, String)> = Vec::new();
    let mut expect_def_name = false;

    let push_tok = |tokens: &mut Vec<(Option<&'static str>, String)>,
                    cls: Option<&'static str>,
                    text: String| {
        if cls.is_none() {
            if let Some((None, last)) = tokens.last_mut() {
                last.push_str(&text);
                return;
            }
        }
        tokens.push((cls, text));
    };

    while i < n {
        let ch = chars[i];

        // Line comment
        if ch == '#' {
            let start = i;
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            push_tok(&mut tokens, Some("tok-cmt"), chars[start..i].iter().collect());
            continue;
        }

        // String literal (including f/r/b prefix)
        let is_prefixed_str = matches!(ch, 'f' | 'r' | 'b' | 'F' | 'R' | 'B')
            && i + 1 < n
            && matches!(chars[i + 1], '"' | '\'');
        if ch == '"' || ch == '\'' || is_prefixed_str {
            let start = i;
            if is_prefixed_str {
                i += 1;
            }
            let quote = chars[i];
            let is_triple = i + 2 < n && chars[i + 1] == quote && chars[i + 2] == quote;
            i += if is_triple { 3 } else { 1 };
            while i < n {
                if is_triple {
                    if i + 2 < n && chars[i] == quote && chars[i + 1] == quote && chars[i + 2] == quote
                    {
                        i += 3;
                        break;
                    }
                    i += 1;
                } else {
                    if chars[i] == '\\' && i + 1 < n {
                        i += 2;
                        continue;
                    }
                    if chars[i] == quote {
                        i += 1;
                        break;
                    }
                    if chars[i] == '\n' {
                        break;
                    }
                    i += 1;
                }
            }
            push_tok(&mut tokens, Some("tok-str"), chars[start..i].iter().collect());
            expect_def_name = false;
            continue;
        }

        // Decorator (@torch.no_grad, etc.)
        if ch == '@' && i + 1 < n && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_') {
            let start = i;
            i += 1;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                i += 1;
            }
            push_tok(&mut tokens, Some("tok-dec"), chars[start..i].iter().collect());
            expect_def_name = false;
            continue;
        }

        // Numeric literal (int, float, scientific like 1e-5 or 1e9)
        if ch.is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            if i < n && chars[i] == '.' && i + 1 < n && chars[i + 1].is_ascii_digit() {
                i += 1;
                while i < n && (chars[i].is_ascii_digit() || chars[i] == '_') {
                    i += 1;
                }
            }
            if i < n && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < n && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < n && chars[j].is_ascii_digit() {
                    i = j;
                    while i < n && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            push_tok(&mut tokens, Some("tok-num"), chars[start..i].iter().collect());
            expect_def_name = false;
            continue;
        }

        // Identifiers, keywords, builtins, function names
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let next_is_call = i < n && chars[i] == '(';

            let cls = if expect_def_name {
                expect_def_name = false;
                Some("tok-fn")
            } else if KEYWORDS.contains(&ident.as_str()) {
                if ident == "def" || ident == "class" {
                    expect_def_name = true;
                }
                Some("tok-kw")
            } else if BUILTINS.contains(&ident.as_str()) {
                Some("tok-bi")
            } else if next_is_call {
                Some("tok-fn")
            } else {
                None
            };
            push_tok(&mut tokens, cls, ident);
            continue;
        }

        // Everything else (whitespace, punctuation, operators)
        if !ch.is_whitespace() {
            expect_def_name = false;
        }
        push_tok(&mut tokens, None, ch.to_string());
        i += 1;
    }

    tokens
}

/// Tactile shellsession / Rust / Python / TOML code window with one-click copy.
#[component]
fn CodeWindow(lang: &'static str, code: &'static str) -> Element {
    let mut copied = use_signal(|| false);
    let highlighted = (lang == "python").then(|| highlight_python(code));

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
                code {
                    if let Some(tokens) = highlighted {
                        for (ti, (cls, text)) in tokens.into_iter().enumerate() {
                            if let Some(c) = cls {
                                span { key: "tk-{ti}", class: "{c}", "{text}" }
                            } else {
                                span { key: "tk-{ti}", "{text}" }
                            }
                        }
                    } else {
                        "{code}"
                    }
                }
            }
        }
    }
}

/// Lil'Log-style BibTeX citation block rendered in the site's warm-ivory code window style.
#[component]
fn ArticleCitation(title: &'static str, date: &'static str, slug: &'static str) -> Element {
    let mut copied = use_signal(|| false);

    let mut date_parts = date.split_whitespace();
    let month = date_parts.next().unwrap_or("");
    let year = date_parts.next().unwrap_or("2026");

    let key_suffix: String = slug
        .split('-')
        .take(2)
        .map(|s| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>())
        .collect();
    let cite_key = format!("mathew{year}{key_suffix}");
    let url = format!("https://aaronjoseph.github.io/aaronjoseph/?blog={slug}");

    let bibtex = format!(
        "@article{{{cite_key},\n  title   = \"{title}\",\n  author  = \"Mathew, Aaron Joseph\",\n  journal = \"aaronjoseph.github.io/aaronjoseph\",\n  year    = \"{year}\",\n  month   = \"{month}\",\n  url     = \"{url}\"\n}}"
    );
    let bibtex_for_copy = bibtex.clone();

    rsx! {
        section { class: "article-cite", aria_label: "Citation",
            div { class: "article-cite-label", "Cited as:" }
            div { class: "code-win article-cite-win",
                div { class: "code-win-head",
                    span { class: "code-win-lang", "bibtex" }
                    button {
                        class: if copied() { "code-win-copy is-copied" } else { "code-win-copy" },
                        r#type: "button",
                        title: "Copy BibTeX citation",
                        aria_label: "Copy BibTeX citation",
                        onclick: move |_| {
                            let escaped = js_escape_string(&bibtex_for_copy);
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
                    code {
                        span { class: "tok-kw", "@article" }
                        "{{"
                        span { class: "tok-fn", "{cite_key}" }
                        ",\n  "
                        span { class: "tok-bi", "title" }
                        "   = "
                        span { class: "tok-str", "\"{title}\"" }
                        ",\n  "
                        span { class: "tok-bi", "author" }
                        "  = "
                        span { class: "tok-str", "\"Mathew, Aaron Joseph\"" }
                        ",\n  "
                        span { class: "tok-bi", "journal" }
                        " = "
                        span { class: "tok-str", "\"aaronjoseph.github.io/aaronjoseph\"" }
                        ",\n  "
                        span { class: "tok-bi", "year" }
                        "    = "
                        span { class: "tok-str", "\"{year}\"" }
                        ",\n  "
                        span { class: "tok-bi", "month" }
                        "   = "
                        span { class: "tok-str", "\"{month}\"" }
                        ",\n  "
                        span { class: "tok-bi", "url" }
                        "     = "
                        span { class: "tok-str", "\"{url}\"" }
                        "\n}}"
                    }
                }
            }
        }
    }
}

/// Clean numbered References list rendered below "Cited as:" at the bottom of an article.
#[component]
fn ArticleReferences(references: &'static [ArticleReference]) -> Element {
    if references.is_empty() {
        return rsx! {};
    }

    rsx! {
        section { class: "article-refs", aria_label: "References",
            div { class: "article-cite-label", "References" }
            ol { class: "article-refs-list",
                for (i, item) in references.iter().enumerate() {
                    li { key: "ref-{i}", class: "article-refs-item",
                        span { class: "article-refs-num", "[{i + 1}]" }
                        span { class: "article-refs-body",
                            strong {
                                {
                                    if item.label.ends_with('.') {
                                        format!("{} ", item.label)
                                    } else {
                                        format!("{}. ", item.label)
                                    }
                                }
                            }
                            "{item.detail} — "
                            a {
                                class: "article-ref-link",
                                href: "{item.url}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "{item.url}"
                            }
                        }
                    }
                }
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

    // Update document.title, meta description, and canonical link for SEO & browser tabs
    {
        let doc_title = js_escape_string(&format!("{} — Aaron Joseph Mathew", post.title));
        let doc_desc = js_escape_string(post.subtitle);
        let doc_canonical = format!(
            "https://aaronjoseph.github.io/aaronjoseph/?blog={}",
            post.slug
        );
        use_effect(move || {
            let js = format!(
                "document.title = '{doc_title}'; \
                 const md = document.querySelector('meta[name=\"description\"]'); \
                 if (md) md.setAttribute('content', '{doc_desc}'); \
                 let lc = document.querySelector('link[rel=\"canonical\"]'); \
                 if (!lc) {{ lc = document.createElement('link'); lc.setAttribute('rel', 'canonical'); document.head.appendChild(lc); }} \
                 lc.setAttribute('href', '{doc_canonical}');"
            );
            document::eval(&js);
        });
    }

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
                            "if (window.__ajmArticleScrollHandler) { window.removeEventListener('scroll', window.__ajmArticleScrollHandler); } \
                             document.title = 'Aaron Joseph Mathew — Senior AI & Search Systems Engineer'; \
                             const lc = document.querySelector('link[rel=\"canonical\"]'); \
                             if (lc) lc.setAttribute('href', 'https://aaronjoseph.github.io/aaronjoseph/'); \
                             window.scrollTo({ top: 0, behavior: 'instant' });",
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
                            ArticleBlock::TokenEmbeddingLab => rsx! {
                                div { key: "te-{idx}", class: "article-nb-wrap",
                                    TokenEmbeddingLab {}
                                }
                            },
                            ArticleBlock::TransformerFlowSketch => rsx! {
                                div { key: "tf-{idx}", class: "article-nb-wrap",
                                    TransformerFlowSketch {}
                                }
                            },
                            ArticleBlock::TransformerArchDiagram(focus) => rsx! {
                                div { key: "ta-{idx}", class: "article-nb-wrap",
                                    TransformerArchDiagram { focus: *focus }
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
                            ArticleBlock::NotebookChecklist {
                                stamp,
                                lead,
                                items,
                                footer_note,
                                link,
                            } => rsx! {
                                div { key: "nc-{idx}", class: "article-nb-wrap",
                                    aside { class: "nb-yellow-pad",
                                        if !stamp.is_empty() {
                                            div { class: "nb-yellow-head",
                                                span { class: "nb-yellow-stamp", "{stamp}" }
                                            }
                                        }
                                        p { class: "nb-yellow-lead",
                                            InlineProse { text: *lead }
                                        }
                                        ul { class: "nb-yellow-list",
                                            for (bi, item) in items.iter().enumerate() {
                                                li { key: "nci-{bi}", class: "nb-yellow-item",
                                                    span { class: "nb-yellow-bullet", "•" }
                                                    span { class: "nb-yellow-text",
                                                        InlineProse { text: *item }
                                                    }
                                                }
                                            }
                                        }
                                        if !footer_note.is_empty() || link.is_some() {
                                            div { class: "nb-yellow-foot",
                                                if !footer_note.is_empty() {
                                                    p { class: "nb-yellow-note",
                                                        InlineProse { text: *footer_note }
                                                    }
                                                }
                                                if let Some((label, href)) = link {
                                                    a {
                                                        class: "nb-yellow-link",
                                                        href: "{href}",
                                                        target: "_blank",
                                                        rel: "noopener noreferrer",
                                                        "{label} ↗"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                        }
                    }
                }

                ArticleCitation {
                    title: post.title,
                    date: post.date,
                    slug: post.slug,
                }

                ArticleReferences {
                    references: post.references,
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
                                                h2 { class: "blog-tl-title",
                                                    RichTitle { title: post.title }
                                                }
                                                div { class: "blog-tl-topic", "{post.topic} · {post.read_time}" }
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
