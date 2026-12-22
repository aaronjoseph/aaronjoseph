#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MetricTone {
    Default,
    Accent,
    Signal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NotebookComparison {
    pub label: &'static str,
    pub before: &'static str,
    pub after: &'static str,
    pub delta: &'static str,
    pub tone: MetricTone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CalloutStyle {
    PurpleDashed,
    GreenCheck,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NotebookCallout {
    pub style: CalloutStyle,
    pub title: &'static str,
    pub body: &'static str,
    pub link: Option<(&'static str, &'static str)>, // (label, url)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StickyTone {
    Yellow,
    Pink,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct StickyNote {
    pub tone: StickyTone,
    pub title: &'static str,
    pub items: &'static [&'static str],
}

pub struct DeepDiveSection {
    pub heading: &'static str,
    pub points: &'static [&'static str],
}

pub struct DeepDiveProject {
    pub id: &'static str,
    pub company: &'static str,
    pub company_id: &'static str,
    pub period: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub one_liner: &'static str,
    pub headline_badges: &'static [(&'static str, MetricTone)],
    pub flow: &'static str,
    pub comparisons: &'static [NotebookComparison],
    pub callouts: &'static [NotebookCallout],
    pub sticky_notes: &'static [StickyNote],
    pub key_outcomes: &'static [(&'static str, &'static str, MetricTone)],
    pub sections: &'static [DeepDiveSection],
    pub stack: &'static [(&'static str, bool)],
}

pub struct Role {
    pub id: &'static str,
    pub company: &'static str,
    pub title: &'static str,
    pub period: &'static str,
    pub location: &'static str,
    pub badge: Option<&'static str>,
    pub current: bool,
    pub story_kicker: &'static str,
    pub story_headline: &'static str,
    pub story_body: &'static str,
    pub story_takeaway: &'static str,
    pub bullets: &'static [&'static str],
}

pub struct SkillGroup {
    pub id: &'static str,
    pub filter_label: &'static str,
    pub title: &'static str,
    pub items: &'static [(&'static str, bool)],
}

pub struct Education {
    pub kind: &'static str,
    pub school: &'static str,
    pub degree: &'static str,
    pub location: &'static str,
    pub url: Option<(&'static str, &'static str)>,
}

pub struct Certification {
    pub issuer: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub url: &'static str,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchFocus {
    Inputs,
    Embeddings,
    Positional,
    Attention,
    StacksAndHead,
    CacheAndSearch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ArticleReference {
    pub label: &'static str,
    pub detail: &'static str,
    pub url: &'static str,
}

pub enum ArticleBlock {
    Heading(&'static str),
    Paragraph(&'static str),
    Code {
        lang: &'static str,
        code: &'static str,
    },
    ArchitectureFlow(&'static str),
    HexagonalSketch,
    WorkspaceLayoutSketch,
    AsyncCacheSketch,
    OnnxPoolSketch,
    CpuExecutionRaceSketch,
    MemoryLayoutRaceSketch,
    TokenEmbeddingLab,
    TransformerFlowSketch,
    TransformerArchDiagram(ArchFocus),
    NotebookChecklist {
        stamp: &'static str,
        lead: &'static str,
        items: &'static [&'static str],
        footer_note: &'static str,
        link: Option<(&'static str, &'static str)>,
    },
    Bullets(&'static [(&'static str, &'static str)]),
    FieldNotes {
        stamp: &'static str,
        comparisons: &'static [NotebookComparison],
        callouts: &'static [NotebookCallout],
        sticky_notes: &'static [StickyNote],
    },
}

pub struct BlogPost {
    pub slug: &'static str,
    pub date: &'static str,
    pub year: &'static str,
    pub topic: &'static str,
    pub read_time: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub tags: &'static [&'static str],
    pub blocks: &'static [ArticleBlock],
    pub references: &'static [ArticleReference],
}

pub const EMAIL: &str = "aaronjosephmathew@gmail.com";
pub const PHONE: &str = "+91 9844348064";
pub const LINKEDIN_URL: &str = "https://www.linkedin.com/in/aaron-joseph-mathew-4b425b71/";
pub const GITHUB_URL: &str = "https://github.com/aaronjoseph";
pub const X_URL: &str = "https://twitter.com/AaronJosephMath";

pub const SUMMARY: &str = "Senior AI Engineer with 9+ years across analytics, machine learning and AI engineering, focused on production search, ranking and reliable ML systems. Worked on search systems handling up to 12,000 requests per second, with reliability work across data pipelines and APIs. Cut Search 2.0 median (P50) latency by 50% and compute footprint by 95% via Rust migration. Experience includes learning-to-rank pipelines, LLM evaluation, observability for agentic workflows, and Python and Rust services.";

pub const DEEP_DIVE_PROJECTS: &[DeepDiveProject] = &[
    DeepDiveProject {
        id: "bb-search-rust",
        company: "Best Buy",
        company_id: "bestbuy",
        period: "May 2025 – Present",
        category: "Search System",
        title: "Flask → FastAPI → Rust (Axum) & GKE ARM C4A",
        one_liner: "Migrated GKE from x86 to ARM C4A and consolidated three Python microservices (Product Search, Recall, Reranker) into one hexagonal Rust/Axum binary — delivering 28× lower compute cost, 190× RAM savings, and −50% P50 latency.",
        headline_badges: &[
            ("28× compute · 190× RAM", MetricTone::Accent),
            ("−50% P50 · −14% / turn", MetricTone::Signal),
            ("3→1 service consolidation", MetricTone::Signal),
            ("−30% ARM C4A · −57% idle", MetricTone::Default),
        ],
        flow: "Client Traffic → GKE ARM C4A HPA → Rust/Axum Hexagonal Monolith (api → domain ← infra) → [Vertex AI Matching Engine Fan-Out | Spanner Variations | Redis Bulkheads | Pod-Local NER LRU | In-Process ONNX LTR]",
        comparisons: &[
            NotebookComparison {
                label: "Deployment & Compute Cost",
                before: "3 Python services (Search, Recall, Reranker)",
                after: "1 hexagonal Rust/Axum binary",
                delta: "28× compute · 190× RAM",
                tone: MetricTone::Accent,
            },
            NotebookComparison {
                label: "Agentic Cost / Turn",
                before: "Python search baseline",
                after: "Rust/Axum search path",
                delta: "−14% cost / turn",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "GKE x86 → ARM C4A (Titanium)",
                before: "x86 n1-standard-16",
                after: "ARM c4a-standard-16",
                delta: "−30% latency",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Search P50 & P99 Latency",
                before: "Python multi-hop pipeline",
                after: "In-process Rust/Axum",
                delta: "−50% P50 · sharp P99 drop",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Idle / Low-Traffic Node Pool",
                before: "c4a-standard-16",
                after: "c4a-highcpu-8",
                delta: "−57% idle cost/node",
                tone: MetricTone::Accent,
            },
        ],
        callouts: &[
            NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Platform Win · x86 n1-standard-16 → ARM c4a-standard-16",
                body: "Partnered with the Platform team to evaluate and adopt Google Cloud's Arm/Titanium-backed C4A instances across AML, delivering an immediate 30% search latency drop and 20% fewer compute pods even before the Rust rewrite.",
                link: Some(("Deep dive: Google Cloud Titanium ↗", "https://cloud.google.com/titanium")),
            },
            NotebookCallout {
                style: CalloutStyle::PurpleDashed,
                title: "Why 3→1 Hexagonal Monolith + Bulkheads + In-Process Inference?",
                body: "Consolidating Product Search, Recall, and Reranker behind explicit domain ports (api → domain ← infra) eliminated internal network hops, JSON serialization, and inter-service auth overhead. Concurrent Vertex AI Matching Engine fan-out, Spanner variation expansion, isolated Redis bulkheads, pod-local NER LRU caching, and in-process ONNX Runtime inference (XGBoost LTR & linear models) now run cleanly inside one GC-free binary.",
                link: None,
            },
        ],
        sticky_notes: &[
            StickyNote {
                tone: StickyTone::Yellow,
                title: "3→1 Rust Consolidation",
                items: &[
                    "28× compute cost & 190× RAM savings",
                    "−50% Search P50 & major P99 tail drop",
                    "~14% lower cost per agent turn (~$180K/yr)",
                    "Single-artifact cargo-chef ARM64 release",
                ],
            },
            StickyNote {
                tone: StickyTone::Pink,
                title: "Safe Cutover & Right-Sizing",
                items: &[
                    "Automated Python-vs-Rust query comparator",
                    "Unified OpenTelemetry & Cloud Trace spans",
                    "c4a-standard-16 → c4a-highcpu-8 (−57% idle)",
                    "RPS-aware HPA tuned for peak events",
                ],
            },
        ],
        key_outcomes: &[
            ("28×", "Compute cost reduction", MetricTone::Accent),
            ("190×", "RAM savings (GC-free Rust)", MetricTone::Accent),
            ("−50%", "Search P50 latency cut", MetricTone::Signal),
            ("−14%", "Agent cost per turn", MetricTone::Signal),
            ("3 → 1", "Microservices consolidated", MetricTone::Signal),
            ("−57%", "Idle node cost (highcpu-8)", MetricTone::Default),
        ],
        sections: &[
            DeepDiveSection {
                heading: "1 · GKE Architecture: x86 → ARM C4A (Titanium)",
                points: &[
                    "Independently identified the 3-generation jump from x86 n1-standard-16 to ARM c4a-standard-16 on Google Cloud Titanium and worked with the Platform team to drive adoption across AML.",
                    "Delivered an immediate 30% latency reduction and 20% pod-count drop from the hardware/architecture upgrade alone.",
                ],
            },
            DeepDiveSection {
                heading: "2 · 3-to-1 Consolidation: Flask (Seldon) → FastAPI → Hexagonal Rust (Axum)",
                points: &[
                    "Evolved the Search 2.0 and AskBlue serving platform from Flask (Seldon Wrapper) to FastAPI, then consolidated three separate Python microservices — Product Search, Recall, and Reranker — into a single modular Rust (Axum) service built on strict hexagonal architecture (api → domain ← infra).",
                    "Executed as an incremental vertical-slice port, moving recall and reranking in-process behind explicit domain ports to eliminate internal network hops, JSON serialization, and inter-service auth overhead.",
                    "Integrated concurrent Vertex AI Matching Engine fan-out, Cloud Spanner variation expansion, isolated per-service Redis connection bulkheads (preventing large metadata batches from head-of-line-blocking small LTR lookups), pod-local NER LRU caching, and in-process ONNX Runtime inference for both XGBoost LTR and linear models.",
                    "Combining Rust's garbage-collector-free memory efficiency with 3-to-1 deployment consolidation achieved a 28× compute cost reduction, 190× RAM savings, halved Search P50 latency (−50%), drove a steep P99 tail-latency reduction, saved ~$180K/yr (~$500/day), and lowered AskBlue per-turn agentic cost by ~14%.",
                ],
            },
            DeepDiveSection {
                heading: "3 · Idle Cost Right-Sizing (c4a-standard-16 → c4a-highcpu-8)",
                points: &[
                    "Because the Rust monolith needed a fraction of Python's RAM, downsized the node pool from c4a-standard-16 to c4a-highcpu-8 — cutting idle/low-traffic per-node compute costs by 57%.",
                    "Paired with RPS-based Kubernetes HPA scaling to stay lean overnight while expanding smoothly for holiday peaks.",
                ],
            },
            DeepDiveSection {
                heading: "4 · DataFrames → Native Rust Structs & cargo-chef ARM64 Builds",
                points: &[
                    "Replaced Python Polars DataFrame pipelines in the hot request path with strongly typed, low-copy Rust structs, borrowed slices, small domain collections, and zero-cost iterators — avoiding per-request schema setup, Arrow buffer allocations, and Python↔FFI crossings.",
                    "Modelling candidates, ranking features, scores, and grouped results directly in contiguous Rust memory eliminated intermediate materializations and heap churn, making feature assembly and merging far more CPU-cache friendly.",
                    "Built cargo-chef-optimized ARM64 Docker releases with aggressive LLVM flags (opt-level = 3 across dependencies, Fat LTO, and codegen-units = 1), enabling fast cached CI builds, cross-crate inlining across hexagonal layers, and lean ARM Neoverse (C4A) machine code.",
                ],
            },
            DeepDiveSection {
                heading: "5 · De-Risking Production Cutover & Unified Observability",
                points: &[
                    "Paired the rollout with an automated Python-vs-Rust query comparator that continuously replayed traffic to verify API contract, search relevancy, and latency parity before shifting live traffic.",
                    "Preserved microservice-clear visibility inside the single binary through unified OpenTelemetry and Google Cloud Trace instrumentation with distinct spans per logical stage.",
                    "Delivered compile-time safety and a far simpler single-artifact release model across the consolidated Search 2.0 serving stack.",
                ],
            },
        ],
        stack: &[
            ("Rust", true),
            ("Axum", true),
            ("Hexagonal Monolith", true),
            ("Vertex AI Matching Engine", true),
            ("Cloud Spanner", true),
            ("ONNX Runtime (LTR)", true),
            ("Redis Bulkheads", true),
            ("GKE ARM C4A / Titanium", true),
            ("cargo-chef · Fat LTO", false),
            ("OpenTelemetry / Cloud Trace", false),
            ("NER LRU Cache", false),
            ("FastAPI / Flask (Seldon)", false),
        ],
    },
    DeepDiveProject {
        id: "bb-search-onnx-esci",
        company: "Best Buy",
        company_id: "bestbuy",
        period: "May 2025 – Present",
        category: "Search System",
        title: "ONNX LTR Inference & GPU ESCI Caching",
        one_liner: "Compiled Python LTR scoring to single-digit-ms ONNX Runtime (3× faster) and resolved severe GPU ESCI tail-latency spikes (>95% drop) via async write-back caching.",
        headline_badges: &[
            ("3× faster LTR (single-digit ms)", MetricTone::Signal),
            ("25× lower ESCI tail spikes", MetricTone::Accent),
        ],
        flow: "Search Query → [NER · Sparse Retrieval · GPU ESCI + Async Write-Back Cache] → ONNX Runtime LTR Ranker",
        comparisons: &[
            NotebookComparison {
                label: "GPU ESCI Tail Latency",
                before: "Multi-second spikes",
                after: "Sub-second steady",
                delta: "25× faster tail (−96%)",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "LTR Inference Latency",
                before: "Python scorer",
                after: "ONNX Runtime (single-digit ms)",
                delta: "3× faster (−67%)",
                tone: MetricTone::Accent,
            },
        ],
        callouts: &[NotebookCallout {
            style: CalloutStyle::PurpleDashed,
            title: "Keeping Async Workers Free",
            body: "ONNX sessions run inside a bounded per-branch session pool offloaded via spawn_blocking so CPU-bound scoring never starves async Redis/network reader tasks under load, while ESCI writes happen asynchronously in the background.",
            link: None,
        }],
        sticky_notes: &[],
        key_outcomes: &[
            ("3×", "Faster LTR inference", MetricTone::Signal),
            ("−96%", "ESCI tail-latency reduction", MetricTone::Accent),
            ("Single-digit", "Millisecond LTR scoring", MetricTone::Signal),
        ],
        sections: &[
            DeepDiveSection {
                heading: "Problem & Context",
                points: &[
                    "Python-based Learning-to-Rank inference added avoidable scoring latency on every search query.",
                    "Intermittent multi-second spikes on the GPU-hosted ESCI relevance model cascaded into overall Search slowdowns and stability issues.",
                ],
            },
            DeepDiveSection {
                heading: "Architecture & Key Decisions",
                points: &[
                    "Migrated Python LTR inference to ONNX Runtime, achieving 3× lower inference latency with predictable single-digit-millisecond scoring.",
                    "Introduced asynchronous write-back caching and stripped unnecessary logging overhead on the GPU-hosted ESCI service, slashing tail-latency spikes by ~96% (25× improvement).",
                    "Supported production setup and ongoing upgrades of NER, sparse, and ESCI models across the search stack.",
                ],
            },
        ],
        stack: &[
            ("ONNX Runtime", true),
            ("Learning to Rank", true),
            ("ESCI", true),
            ("NER / Sparse Models", false),
            ("Async Write-Back Cache", false),
            ("GPU Serving", false),
        ],
    },
    DeepDiveProject {
        id: "bb-agentic-tracing",
        company: "Best Buy",
        company_id: "bestbuy",
        period: "May 2025 – Present",
        category: "Agentic AI · Observability",
        title: "Agentic Tracing (Arize Phoenix → Cloud Trace), TTFT & On-Call",
        one_liner: "Migrated agentic tracing from an inefficient Cloud Run Arize Phoenix collector to Google Cloud Trace, uncovered latency spikes to cut pre-launch TTFT by 20%, and wired Cloud Monitoring + GoAlert on-call routines.",
        headline_badges: &[
            ("−20% pre-launch TTFT", MetricTone::Signal),
            ("Arize Phoenix → Cloud Trace", MetricTone::Accent),
            ("Cloud Monitoring · GoAlert", MetricTone::Default),
        ],
        flow: "Agentic AI I/O → Cloud Trace + Structured Logs → Gemma vs. Gemini Dashboards → Cloud Alerting → GoAlert On-Call",
        comparisons: &[
            NotebookComparison {
                label: "Trace Collector & Backend",
                before: "Arize Phoenix (Cloud Run)",
                after: "Google Cloud Trace",
                delta: "Native · Low-overhead",
                tone: MetricTone::Accent,
            },
            NotebookComparison {
                label: "Pre-Launch Agent TTFT",
                before: "Pre-launch baseline",
                after: "Optimized critical path",
                delta: "−20% TTFT",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Incident Response",
                before: "Ad-hoc debugging",
                after: "Monitoring + GoAlert",
                delta: "Eng & DS on-call",
                tone: MetricTone::Signal,
            },
        ],
        callouts: &[
            NotebookCallout {
                style: CalloutStyle::PurpleDashed,
                title: "Why Move Off Arize Phoenix on Cloud Run?",
                body: "The Arize Phoenix trace collector was inefficient on our Cloud Run instance. Migrating the entire tracing pipeline to managed Google Cloud Trace + structured Cloud Logging unlocked reliable request-level visibility across every agentic hop.",
                link: None,
            },
            NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Pre-Launch Latency Triage & On-Call Readiness",
                body: "Pinpointed the exact agentic spans causing latency spikes to cut pre-launch TTFT by 20%, and coupled live dashboards with Cloud Alerting + GoAlert rotations so engineers and scientists can triage production issues cleanly.",
                link: None,
            },
        ],
        sticky_notes: &[StickyNote {
            tone: StickyTone::Yellow,
            title: "Observability & On-Call Stack",
            items: &[
                "End-to-end Cloud Trace spans + structured agentic I/O logs",
                "Live model dashboards comparing fine-tuned Gemma vs. Gemini",
                "Alert policies routed into GoAlert for engineer & scientist on-call",
            ],
        }],
        key_outcomes: &[
            ("−20%", "Pre-launch TTFT reduction", MetricTone::Signal),
            ("Cloud Trace", "Replaced Cloud Run Phoenix", MetricTone::Accent),
            ("GoAlert", "Eng & DS on-call routing", MetricTone::Signal),
            ("Gemma vs Gemini", "Live model dashboards", MetricTone::Default),
        ],
        sections: &[
            DeepDiveSection {
                heading: "1 · Arize Phoenix → Google Cloud Trace Migration",
                points: &[
                    "Migrated the entire agentic tracing pipeline off Arize Phoenix — whose trace collector ran inefficiently on our Cloud Run instance — onto native Google Cloud Trace paired with Cloud Logging and structured agentic I/O logs.",
                    "Established organization-wide request-level span visibility across prompts, tool invocations, retrieval hops, and LLM responses.",
                ],
            },
            DeepDiveSection {
                heading: "2 · Pre-Launch Latency Diagnostics (−20% TTFT)",
                points: &[
                    "Used request-level Cloud Trace waterfalls to uncover bottlenecks in the agentic orchestration where latencies were spiking.",
                    "Eliminated critical-path stalls during initial pre-launch testing, cutting Time to First Token (TTFT) by 20% ahead of initial release.",
                ],
            },
            DeepDiveSection {
                heading: "3 · Monitoring, Alerting & GoAlert On-Call",
                points: &[
                    "Contributed monitoring dashboards comparing in-house fine-tuned Gemma models against Gemini models across latency and runtime behavior.",
                    "Set up Cloud Monitoring & Alerting integrated with GoAlert on-call routines so both engineers and data scientists could reliably triage and handle production issues when on call.",
                ],
            },
        ],
        stack: &[
            ("Google Cloud Trace", true),
            ("Cloud Monitoring", true),
            ("GoAlert", true),
            ("Cloud Logging", true),
            ("Arize Phoenix → GCP", false),
            ("Gemini / Gemma", false),
            ("Cloud Run", false),
        ],
    },
    DeepDiveProject {
        id: "bb-agentic-ai",
        company: "Best Buy",
        company_id: "bestbuy",
        period: "May 2025 – Present",
        category: "Agentic AI · Tooling & Evals",
        title: "LLM-as-a-Judge Evals & Unified Rust/Dioxus Suite",
        one_liner: "Automated LLM-as-a-judge regression evals (1–2 days → <1 hr) and evolved a plain chat-only Chainlit UI into a full Rust/Dioxus suite (Chat Comparator, Perf Test, Regression & utilities) under one endpoint.",
        headline_badges: &[
            ("1–2 days → <1 hr eval", MetricTone::Signal),
            ("27× lower UI compute", MetricTone::Accent),
            ("Single-endpoint Dioxus suite", MetricTone::Default),
        ],
        flow: "Unified Dioxus Suite [Chat Comparator · Perf Test · Regression · Utilities] → LLM-as-a-Judge & Endpoint Smoke Tests → Automated Release Validation",
        comparisons: &[
            NotebookComparison {
                label: "Product Release Validation",
                before: "1–2 days manual",
                after: "<1 hr automated",
                delta: "24×+ faster",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Internal AI Workbench",
                before: "Chat-only Chainlit / Streamlit",
                after: "Unified Dioxus Suite",
                delta: "27× lower compute",
                tone: MetricTone::Accent,
            },
        ],
        callouts: &[NotebookCallout {
            style: CalloutStyle::GreenCheck,
            title: "One Endpoint for the Entire AI Workflow",
            body: "Consolidated scattered manual scripts and a chat-only Chainlit UI into a single Rust/Dioxus app covering Chat Comparator, Self-Service Perf Testing, Regression Evals, and everyday engineering utilities.",
            link: None,
        }],
        sticky_notes: &[],
        key_outcomes: &[
            ("<1 hr", "Regression validation", MetricTone::Signal),
            ("27×", "Lower UI compute (Dioxus)", MetricTone::Accent),
            ("1 endpoint", "Comparator · Perf · Regression", MetricTone::Accent),
        ],
        sections: &[
            DeepDiveSection {
                heading: "1 · Automated Evaluation & Self-Service Testing",
                points: &[
                    "Built an LLM-as-a-judge regression suite, API comparator, endpoint smoke tests, and self-service performance testing — cutting product validation from 1–2 days to under 1 hour.",
                    "Enabled engineers and scientists to catch quality and latency regressions before formal performance runs.",
                ],
            },
            DeepDiveSection {
                heading: "2 · Unified Rust/Dioxus Engineering Suite",
                points: &[
                    "Transformed a plain vanilla chat-only Chainlit UI (and Streamlit tooling) into a full self-service Rust/Dioxus suite under a single endpoint — bringing together Chat Comparator, Perf Testing, Regression Evaluation, and everyday engineering utilities.",
                    "Cut UI container compute costs by 27× while maintaining or improving responsiveness.",
                ],
            },
        ],
        stack: &[
            ("LLM-as-a-Judge", true),
            ("Dioxus (Rust)", true),
            ("Gemini / Gemma", true),
            ("Google ADK", false),
            ("Chainlit", false),
            ("Streamlit", false),
        ],
    },
    DeepDiveProject {
        id: "fl-ltr-polars",
        company: "Falabella",
        company_id: "falabella",
        period: "Apr 2023 – Apr 2025",
        category: "Ranking & MLOps",
        title: "15-Min LTR Retraining Pipeline with Polars",
        one_liner: "Rebuilt Learning-to-Rank retraining using Polars and Kubernetes CronJobs — cutting model creation from 24 hours to under 15 minutes and cloud spend by >20% across 5 business units.",
        headline_badges: &[
            ("24 hrs → <15 min LTR", MetricTone::Signal),
            (">20% lower cloud cost · 5 BUs", MetricTone::Accent),
            ("Pandas → Polars", MetricTone::Default),
        ],
        flow: "Kubernetes CronJobs → Polars Feature Pipelines → XGBoost LTR Retraining (5 BUs) → NDCG / RPV / CTR Optimization",
        comparisons: &[
            NotebookComparison {
                label: "LTR Model Retraining (5 BUs)",
                before: "24 hours (Pandas)",
                after: "<15 minutes (Polars)",
                delta: "96× faster",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Retraining Cloud Spend",
                before: "Legacy Pandas jobs",
                after: "Polars + K8s CronJobs",
                delta: ">20% cost cut",
                tone: MetricTone::Accent,
            },
        ],
        callouts: &[NotebookCallout {
            style: CalloutStyle::GreenCheck,
            title: "Polars Inside the LTR Retraining Loop",
            body: "Migrated data prep inside the LTR retraining pipeline from Pandas to Polars — slashing CPU and RAM usage, minimizing job failures, and scaling cleanly across five business units via Kubernetes CronJobs.",
            link: None,
        }],
        sticky_notes: &[],
        key_outcomes: &[
            ("<15 min", "LTR retraining (was 24 h)", MetricTone::Signal),
            (">20%", "Cloud cost reduction", MetricTone::Accent),
            ("5 BUs", "Multi-unit ranking scale", MetricTone::Default),
        ],
        sections: &[
            DeepDiveSection {
                heading: "1 · Pandas → Polars LTR Retraining",
                points: &[
                    "Revamped the Learning-to-Rank (LTR) model retraining pipeline using Polars in place of Pandas, cutting model creation time from 24 hours to under 15 minutes across five business units while optimizing for NDCG, RPV, and CTR.",
                    "Improved pipeline maintainability while lowering CPU and RAM consumption and minimizing training job failures.",
                ],
            },
            DeepDiveSection {
                heading: "2 · Kubernetes CronJobs & Cost Efficiency",
                points: &[
                    "Orchestrated scheduled MLOps retraining via Kubernetes CronJobs, reducing cloud infrastructure costs by >20% across all five business units.",
                ],
            },
        ],
        stack: &[
            ("Polars", true),
            ("Learning to Rank", true),
            ("Kubernetes CronJobs", true),
            ("XGBoost", false),
            ("Pandas", false),
        ],
    },
    DeepDiveProject {
        id: "fl-fastapi-migration",
        company: "Falabella",
        company_id: "falabella",
        period: "Apr 2023 – Apr 2025",
        category: "Search Serving",
        title: "Flask → FastAPI Async Migration & Search Reliability",
        one_liner: "Migrated synchronous Flask search APIs to async FastAPI (−40% daily timeouts), added Datadog/Loki/Slack monitoring, and shipped related-keywords search (+7% engagement).",
        headline_badges: &[
            ("−40% daily timeouts", MetricTone::Signal),
            ("+7% engagement · Related Keywords", MetricTone::Accent),
        ],
        flow: "Client Search Traffic → Async FastAPI Services → Model Inference Pipelines → Datadog · Loki · Slack Alerting",
        comparisons: &[
            NotebookComparison {
                label: "Daily API Timeouts",
                before: "Sync Flask",
                after: "Async FastAPI",
                delta: "−40% timeouts",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Search Discovery",
                before: "Baseline search",
                after: "Related-keywords feature",
                delta: "+7% engagement",
                tone: MetricTone::Accent,
            },
        ],
        callouts: &[],
        sticky_notes: &[],
        key_outcomes: &[
            ("−40%", "Daily API timeouts", MetricTone::Signal),
            ("+7%", "User engagement (2 BUs)", MetricTone::Accent),
            ("24/7", "Datadog · Loki · Slack alerts", MetricTone::Default),
        ],
        sections: &[
            DeepDiveSection {
                heading: "1 · Flask → Async FastAPI Serving",
                points: &[
                    "Migrated backend search services from synchronous Flask to async FastAPI, eliminating blocking I/O bottlenecks and reducing daily timeouts by 40%.",
                    "Added continuous monitoring and alerting for API and model-inference pipelines with Slack, Loki, and Datadog.",
                ],
            },
            DeepDiveSection {
                heading: "2 · Search Product Impact",
                points: &[
                    "Built a related-keywords search feature that increased user engagement by 7% across two major business segments.",
                ],
            },
        ],
        stack: &[
            ("FastAPI", true),
            ("Flask", true),
            ("Datadog", true),
            ("Loki", false),
            ("Slack Alerts", false),
        ],
    },
    DeepDiveProject {
        id: "fl-ab-testing",
        company: "Falabella",
        company_id: "falabella",
        period: "Apr 2023 – Apr 2025",
        category: "Experimentation",
        title: "In-House Cookie A/B Testing & Cyber Load Readiness",
        one_liner: "Replaced third-party experimentation vendors with an in-house cookie-based A/B engine ($50K/yr saved) and stress-tested search resilience up to 15,000 RPS ahead of biannual cyber events.",
        headline_badges: &[
            ("Up to 15K RPS cyber load", MetricTone::Accent),
            ("$50K/yr saved", MetricTone::Signal),
            ("Zero 3rd-party dependency", MetricTone::Default),
        ],
        flow: "User Session Cookie Bucketing → Variant Routing → Search Telemetry · Cyber Load Testing (Up to 15K RPS)",
        comparisons: &[NotebookComparison {
            label: "Experimentation Software Spend",
            before: "3rd-party SaaS vendor",
            after: "In-house cookie engine",
            delta: "$50K/yr saved",
            tone: MetricTone::Signal,
        }],
        callouts: &[NotebookCallout {
            style: CalloutStyle::GreenCheck,
            title: "Cyber Load Preparedness: Tested Up to 15,000 RPS",
            body: "Partnered with the cyber team on formal performance & stress testing up to 15K RPS ahead of biannual cyber sales events — validating autoscaling headroom, throughput limits, and tail latency under peak burst traffic.",
            link: None,
        }],
        sticky_notes: &[],
        key_outcomes: &[
            ("15K RPS", "Cyber load-test preparedness", MetricTone::Accent),
            ("$50K/yr", "Software spend eliminated", MetricTone::Signal),
            ("Biannual", "Cyber-event load readiness", MetricTone::Default),
        ],
        sections: &[
            DeepDiveSection {
                heading: "Problem & Context",
                points: &[
                    "Third-party experimentation tooling added recurring annual software spend ($50K/yr) and external integration overhead for search experiments.",
                    "Biannual high-traffic cyber events demanded predictable tail latency and resilience up to 15,000 RPS across the search and ranking stack.",
                ],
            },
            DeepDiveSection {
                heading: "Architecture & Key Decisions",
                points: &[
                    "Partnered with the cyber team on formal performance and stress testing up to 15,000 RPS ahead of biannual cyber sales events to validate system headroom, scaling behavior, and tail latency.",
                    "Engineered a lightweight, cookie-based A/B testing solution in-house, eliminating third-party vendor reliance and saving $50K annually.",
                ],
            },
        ],
        stack: &[
            ("A/B Testing", true),
            ("Cookie Bucketing", true),
            ("Performance Testing", true),
            ("FastAPI", false),
            ("Datadog", false),
        ],
    },
    DeepDiveProject {
        id: "ac-gcp-terraform",
        company: "Accenture AI",
        company_id: "accenture",
        period: "Dec 2020 – Apr 2023",
        category: "Cloud & MLOps",
        title: "GCP Terraform MLOps Automation",
        one_liner: "Standardized dev/stage/prod GCP ML infrastructure with reusable Terraform workflows for consistent, repeatable deployments.",
        headline_badges: &[
            ("−50% manual setup", MetricTone::Signal),
            ("dev · stage · prod IaC", MetricTone::Default),
        ],
        flow: "Terraform Modules (IaC) → Automated GCP Provisioning [dev · stage · prod] → Reproducible ML Workloads",
        comparisons: &[NotebookComparison {
            label: "Environment Setup Effort",
            before: "Manual GCP provisioning",
            after: "Reusable Terraform IaC",
            delta: "−50% setup time",
            tone: MetricTone::Signal,
        }],
        callouts: &[],
        sticky_notes: &[],
        key_outcomes: &[
            ("−50%", "Manual GCP setup effort", MetricTone::Signal),
            ("3 envs", "dev / stage / prod parity", MetricTone::Default),
        ],
        sections: &[DeepDiveSection {
            heading: "Infrastructure Automation",
            points: &[
                "Constructed robust Terraform automation workflows for GCP resource management across dev, stage, and prod ecosystems, cutting manual setup effort by 50% and improving cross-project consistency.",
            ],
        }],
        stack: &[
            ("Terraform", true),
            ("Google Cloud (GCP)", true),
            ("MLOps IaC", true),
            ("Vertex AI", false),
            ("BigQuery", false),
        ],
    },
    DeepDiveProject {
        id: "kf-amfi-risk",
        company: "Kaleidofin",
        company_id: "kaleidofin",
        period: "Jun 2019 – Dec 2020",
        category: "Fintech Risk & Quant Analytics",
        title: "AMFI Mutual Fund Risk Engine & Avoiding the $3.4B Franklin Collapse",
        one_liner: "Scraped AMFI daily NAV feeds and built Sharpe-ratio & credit-quality risk tooling — flagging hidden credit risk behind Franklin MF's +1–2% XIRR edge ahead of its $3.4B collapse.",
        headline_badges: &[
            ("Avoided $3.4B MF collapse", MetricTone::Signal),
            ("AMFI NAV · Sharpe Ratio", MetricTone::Accent),
            ("Underbanked customer protection", MetricTone::Default),
        ],
        flow: "AMFI (India) Daily NAV Scraper → Unified Fund Return Dataset → Risk Engine [Sharpe Ratio · XIRR · Credit Rating Audit] → Safe Fund Shortlist",
        comparisons: &[
            NotebookComparison {
                label: "Fund Selection Screen",
                before: "Surface XIRR & headline ratings",
                after: "Sharpe Ratio + rating-agency audit",
                delta: "Flagged hidden credit risk",
                tone: MetricTone::Signal,
            },
            NotebookComparison {
                label: "Franklin MF Debt Schemes",
                before: "+1–2% higher XIRR (enticing)",
                after: "Excluded from customer offers",
                delta: "Dodged $3.4B collapse",
                tone: MetricTone::Accent,
            },
        ],
        callouts: &[
            NotebookCallout {
                style: CalloutStyle::PurpleDashed,
                title: "Quantitative Screen · Sharpe Ratio = (Rp − Rf) / σp",
                body: "Measured excess return per unit of volatility — where Rp is the mutual fund return, Rf is the risk-free rate, and σp is the standard deviation of the fund's returns — to narrow the entire AMFI fund universe to schemes with genuinely strong risk-adjusted performance.",
                link: None,
            },
            NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Spotting the Franklin Templeton Red Flag Before the Crash",
                body: "Franklin schemes outperformed peers by 1–2% XIRR and looked well-rated on the surface, but deep-diving the holdings revealed risky, lower-grade paper backed by weaker credit rating agencies. We refused to recommend them — safeguarding underbanked customers months before Franklin's $3.4B debt-fund collapse.",
                link: None,
            },
        ],
        sticky_notes: &[StickyNote {
            tone: StickyTone::Yellow,
            title: "Why the Tooling Worked",
            items: &[
                "Scraped AMFI for full historical mutual fund NAVs",
                "Ranked funds by Sharpe Ratio = (Rp − Rf) / σp & XIRR",
                "Audited underlying credit ratings & agency credibility",
                "Protected underbanked customers from $3.4B wipeout",
            ],
        }],
        key_outcomes: &[
            ("$3.4B", "Franklin collapse avoided", MetricTone::Signal),
            ("+1–2% XIRR", "Outlier yield trap flagged", MetricTone::Accent),
            ("AMFI NAV", "Full India MF universe scraped", MetricTone::Default),
        ],
        sections: &[
            DeepDiveSection {
                heading: "1 · AMFI Data Scraping & NAV Capture",
                points: &[
                    "Built an automated scraping pipeline against AMFI (Association of Mutual Funds in India) to continuously capture daily Net Asset Value (NAV) histories across Indian mutual fund schemes.",
                    "Consolidated raw NAV series into an analytical dataset that let the team systematically evaluate and narrow the investment search space rather than relying on broker pitches or headline rankings.",
                ],
            },
            DeepDiveSection {
                heading: "2 · Risk-Adjusted Scoring & Sharpe Ratio Formula",
                points: &[
                    "Engineered quantitative screening tooling on top of the AMFI NAV dataset to compute XIRR and risk-adjusted return metrics, anchored by the Sharpe Ratio: Sharpe Ratio = (Rp − Rf) / σp — where Rp is the portfolio/fund return, Rf is the risk-free benchmark rate, and σp is the standard deviation (volatility) of excess returns.",
                    "Used a strong Sharpe Ratio threshold alongside volatility and drawdown checks to filter for funds that delivered consistent risk-adjusted performance suited to lower-income, underbanked savers.",
                ],
            },
            DeepDiveSection {
                heading: "3 · Exposing Hidden Credit Risk Ahead of the $3.4B Franklin Collapse",
                points: &[
                    "During screening, Franklin Mutual Fund debt schemes stood out by outperforming peer funds by 1–2% XIRR and displaying attractive headline ratings.",
                    "A deeper inspection into the underlying holdings revealed the giveaway: the yield advantage came from insecure, poorly rated debt instruments whose favorable ratings were issued by weaker, lower-tier credit rating agencies rather than top-tier agencies.",
                    "Based on this analysis, we chose not to sponsor or recommend Franklin funds to Kaleidofin's underbanked customers. Months later, Franklin Templeton abruptly wound down six debt funds in a $3.4 billion collapse — validating the risk framework and directly safeguarding customer savings.",
                ],
            },
        ],
        stack: &[
            ("AMFI NAV Scraping", true),
            ("Sharpe Ratio / XIRR", true),
            ("Credit Risk Analysis", true),
            ("Python", true),
            ("Portfolio Analytics", false),
            ("Mutual Funds", false),
        ],
    },
];

/// Add entries here (newest first) to publish blog posts on the dedicated Writing page.
pub const BLOG_POSTS: &[BlogPost] = &[
BlogPost {
    slug: "learning-transformers-from-scratch",
    date: "Dec 2026",
    year: "2026",
    topic: "Search & ML Foundations",
    read_time: "14 min read",
    title: "Learning Transformers from Scratch",
    subtitle: "A copy-pasteable PyTorch worksheet building a tiny encoder–decoder Transformer on \"red running shoes\" and \"blue boots\" — from token IDs and embeddings to masked attention, training, and neural search.",
    tags: &[
        "Transformers",
        "Attention",
        "Embeddings",
        "PyTorch",
        "Search",
    ],
    blocks: &[
        ArticleBlock::Paragraph(
            "We are going to build a small Transformer from scratch in plain PyTorch — no `nn.Transformer` black box, no pretrained weights, and no GPU needed. Every code block below has a Copy button and runs top-to-bottom in a single notebook on a tiny 11-word vocabulary (`red running shoes` and `blue boots`, `11,115` parameters).",
        ),
        ArticleBlock::NotebookChecklist {
            stamp: "",
            lead: "We'll be covering Transformers from scratch. Here's what we're actually going to build and verify together:",
            items: &[
                "Turn plain phrases into padded token batches, and see why `<eos>` is a real target while `<pad>` is just filler.",
                "Swap raw integer IDs for a trainable embedding table — and play with a live 2D space to watch similar words cluster.",
                "Add sinusoidal position encodings so order-blind attention can tell 'red shoes' apart from 'shoes red'.",
                "Write scaled dot-product attention and padding/causal masks by hand, then verify the exact numbers.",
                "Stack multi-head attention, feed-forward layers, residuals, and LayerNorm into a 2-layer encoder–decoder and train it.",
                "Run causal-leakage and padding-invariance checks, test incremental KV caching, and wire the encoder to bi-encoder & cross-encoder search.",
            ],
            footer_note: "Copy each Python cell in order. Training on two phrases drops loss from ~2.9 to < 0.01 — proving the plumbing, masks, and gradients work.",
            link: Some((
                "Reference paper: Vaswani et al. (2017), Attention Is All You Need",
                "https://arxiv.org/html/1706.03762v7",
            )),
        },
        ArticleBlock::Heading("1. Setup, Tokenization, and Why `<eos>` Is Not `<pad>`"),
        ArticleBlock::Paragraph(
            "A Transformer never reads English characters directly; it looks up integer IDs from a fixed vocabulary (`<pad>=0`, `<bos>=1`, `<eos>=2`, `<unk>=3`, `<mask>=4`, `<sep>=5`, followed by content words `red=6`, `running=7`, `shoes=8`, `blue=9`, `boots=10`). Because batched matrix multiplication requires a rectangular tensor `[B, S]`, shorter sequences are right-padded with `0` (`<pad>`).",
        ),
        ArticleBlock::Paragraph(
            "That creates an easy beginner trap: confusing `<eos>` with `<pad>`. In our two-row batch (`[[6, 7, 8, 2], [9, 10, 2, 0]]`), `<eos>` (ID `2`) is a real token the model must learn to predict so generation knows when to stop. `<pad>` (ID `0`) is pure filler that only exists so row 1 fits into the same 4-column matrix as row 0. Every downstream stage — attention keys, cross-entropy loss, and mean pooling — has to ignore `<pad>` explicitly.",
        ),
        ArticleBlock::TransformerArchDiagram(ArchFocus::Inputs),
        ArticleBlock::Code {
            lang: "python",
            code: "import math\nimport torch\nfrom torch import nn\nfrom torch.nn import functional as F\n\ntorch.manual_seed(7)\ntorch.set_num_threads(1)\ntorch.set_printoptions(precision=4, sci_mode=False)\nD, H, DFF = 16, 4, 32\n\nwords = [\"<pad>\", \"<bos>\", \"<eos>\", \"<unk>\", \"<mask>\", \"<sep>\",\n         \"red\", \"running\", \"shoes\", \"blue\", \"boots\"]\nvocab = {w: i for i, w in enumerate(words)}\nPAD, BOS, EOS, UNK, MASK, SEP = range(6)\nV = len(vocab)\n\ndef tokenize(text):\n    return [vocab.get(w, UNK) for w in text.lower().split()]\n\ndef batch_ids(texts):\n    rows = [tokenize(t) + [EOS] for t in texts]\n    width = max(map(len, rows))\n    return torch.tensor([r + [PAD] * (width - len(r)) for r in rows])\n\nsrc = batch_ids([\"red running shoes\", \"blue boots\"])\nsrc_valid = src != PAD\nassert src.shape == (2, 4)\nprint(\"src:\\n\", src)        # [[6, 7, 8, 2], [9, 10, 2, 0]]\nprint(\"green shoes ->\", tokenize(\"green shoes\"))  # [3, 8]",
        },
        ArticleBlock::Heading("2. Why Do We Need a Token Embedding Layer?"),
        ArticleBlock::Paragraph(
            "Once text becomes integers, the obvious naive question is: why not pass `[6, 7, 8, 2]` straight into the first linear layer? Because token IDs are arbitrary dictionary row numbers, not measurements. Feeding raw integers invents fake math: `blue (9)` looks numerically closer to `shoes (8)` than `boots (10)` does (`|9 - 8| = 1 < |10 - 8| = 2`), and `boots` looks 'larger' than `red`.",
        ),
        ArticleBlock::Paragraph(
            "One-hot vectors (`[0, 0, ..., 1, ..., 0]`) remove fake ordering, but every word sits on its own orthogonal axis — so `dot(shoes, boots) = 0` with zero shared features, and a realistic 50,000-word vocabulary would waste 50,000 floats per token. `nn.Embedding(V, D, padding_idx=PAD)` solves both problems at once: it is a learnable `[V, D]` lookup table where backpropagation moves related words into similar directions so downstream attention can generalize. Drag the training slider and click any token below to see the table, 2D vector space, and cosine similarities move together:",
        ),
        ArticleBlock::TokenEmbeddingLab,
        ArticleBlock::TransformerArchDiagram(ArchFocus::Embeddings),
        ArticleBlock::Code {
            lang: "python",
            code: "embedding = nn.Embedding(V, D, padding_idx=PAD)\nx_tokens = embedding(src)\nassert x_tokens.shape == (2, 4, D)\nassert torch.equal(x_tokens[1, 3], torch.zeros(D))  # <pad> row is pinned to 0\n\n# Checkpoint: before attention runs, two occurrences of `red` (6) get identical vectors.\npair = embedding(torch.tensor([6, 6]))\nassert torch.equal(pair[0], pair[1])\nprint(\"Embedding table:\", tuple(embedding.weight.shape), \"-> batch:\", tuple(x_tokens.shape))",
        },
        ArticleBlock::Paragraph(
            "Notice two subtle details that catch almost everyone the first time. First, before attention runs, two occurrences of `red` look up the exact same row — context comes later. Second, pinning `padding_idx=PAD` keeps row `0` at all zeros in the embedding table, **but it does not make attention ignore padding**: the very next step adds sinusoidal position encodings, immediately turning padded hidden states nonzero.",
        ),
        ArticleBlock::Heading("3. Sinusoidal Position Encodings & Full Forward Pass"),
        ArticleBlock::Paragraph(
            "Because self-attention treats its input as an unordered set (`red running shoes` and `shoes running red` produce identical pairwise relationships without order), we scale embeddings by `sqrt(D)` and add fixed sinusoidal position encodings (`sin` on even dims, `cos` on odd dims). Low dimensions oscillate rapidly to separate neighboring positions; high dimensions change slowly to encode long-range offsets.",
        ),
        ArticleBlock::TransformerArchDiagram(ArchFocus::Positional),
        ArticleBlock::Code {
            lang: "python",
            code: "class PositionEncoding(nn.Module):\n    def __init__(self, d=D, max_len=64):\n        super().__init__()\n        assert d % 2 == 0\n        positions = torch.arange(max_len).float().unsqueeze(1)\n        freqs = torch.exp(torch.arange(0, d, 2).float() * (-math.log(10000.0) / d))\n        pe = torch.zeros(max_len, d)\n        pe[:, 0::2] = torch.sin(positions * freqs)\n        pe[:, 1::2] = torch.cos(positions * freqs)\n        self.register_buffer(\"pe\", pe)\n\n    def forward(self, x, offset=0):\n        return x + self.pe[offset : offset + x.size(1)].unsqueeze(0)\n\nposition = PositionEncoding(D)\nx = position(x_tokens * math.sqrt(D))\nassert x.shape == x_tokens.shape\nprint(\"PE(4)[1:3]:\\n\", PositionEncoding(4).pe[1:3])",
        },
        ArticleBlock::Paragraph(
            "From there, every Transformer layer alternates two complementary jobs: **Multi-Head Attention** mixes information *across tokens* (each head computing `softmax(Q · Kᵀ / √Dh + M) · V` in its own subspace), and the **Position-Wise Feed-Forward Network** (`D → D_ff → ReLU → D`) mixes *features within each token* independently. Residual highways (`x + sublayer(x)`) and LayerNorm stabilize gradients as blocks stack up to the final vocabulary projection `lm_head`:",
        ),
        ArticleBlock::TransformerFlowSketch,
        ArticleBlock::Heading("4. Scaled Dot-Product Attention & The Mask Trap"),
        ArticleBlock::Paragraph(
            "Attention math is small enough to verify by hand. On the three-token toy matrix `[[1, 0], [0, 1], [1, 1]]` with identity projections, the third token (`shoes`) assigns softmax weights `[0.2483, 0.2483, 0.5035]` and outputs `[0.7517, 0.7517]`. Apply a lower-triangular causal mask and the second token (`running`) drops its weight on `shoes` to `0.0000`, shifting its output to `[0.3302, 0.6698]`. Scaling by `√Dh` prevents dot products from growing so large that softmax saturates into near-zero gradients.",
        ),
        ArticleBlock::TransformerArchDiagram(ArchFocus::Attention),
        ArticleBlock::Code {
            lang: "python",
            code: "def attention(q, k, v, allowed=None):\n    scores = q @ k.transpose(-2, -1) / math.sqrt(q.size(-1))\n    if allowed is not None:\n        if not allowed.any(dim=-1).all():\n            raise ValueError(\"Every query needs at least one visible key\")\n        scores = scores.masked_fill(~allowed, float(\"-inf\"))\n    weights = torch.softmax(scores, dim=-1)\n    return weights @ v, weights\n\ndef key_mask(ids):\n    return (ids != PAD)[:, None, None, :]                       # [B, 1, 1, S]\n\ndef causal_mask(length):\n    return torch.ones(length, length, dtype=torch.bool).tril()[None, None]\n\n# Verify hand-calculated 3-token attention & causal mask\ntoy = torch.tensor([[1., 0.], [0., 1.], [1., 1.]])\ntoy_out, toy_w = attention(toy, toy, toy)\nassert torch.allclose(toy_out[2], torch.tensor([0.7517, 0.7517]), atol=1e-4)\ncausal_out, causal_w = attention(toy, toy, toy, torch.ones(3, 3, dtype=torch.bool).tril())\nassert causal_w[1, 2] == 0 and torch.allclose(causal_out[1], torch.tensor([0.3302, 0.6698]), atol=1e-4)",
        },
        ArticleBlock::Paragraph(
            "Where bugs hide is in **mask polarity and silent leakage**. Even within PyTorch, `F.scaled_dot_product_attention` treats `True` as *allowed*, while `nn.MultiheadAttention` treats `True` as *blocked*. And during teacher-forced training (feeding `<bos> red running shoes` to predict `red running shoes <eos>`), forgetting the causal mask still gives valid tensor shapes — in fact, loss drops suspiciously fast because position `t` can literally peek at its answer sitting one slot ahead.",
        ),
        ArticleBlock::Heading("5. Multi-Head Attention, Blocks, Training & Silent-Bug Checks"),
        ArticleBlock::Paragraph(
            "Now assemble the complete 2-layer encoder–decoder (`MultiHeadAttention`, `make_ffn`, Post-LN `EncoderBlock` and `DecoderBlock`, and `TinyTransformer`), train it for 250 Adam steps with gradient clipping (`max_norm=1.0`), decode greedily until `<eos>`, and run the two behavioral checks that catch silent bugs:",
        ),
        ArticleBlock::TransformerArchDiagram(ArchFocus::StacksAndHead),
        ArticleBlock::Code {
            lang: "python",
            code: "class MultiHeadAttention(nn.Module):\n    def __init__(self, d=D, heads=H):\n        super().__init__()\n        assert d % heads == 0\n        self.heads, self.dh = heads, d // heads\n        self.q, self.k, self.v, self.out = [nn.Linear(d, d, bias=False) for _ in range(4)]\n\n    def split(self, x):\n        b, n, _ = x.shape\n        return x.reshape(b, n, self.heads, self.dh).transpose(1, 2)\n\n    def forward(self, query, context, allowed=None):\n        z, w = attention(self.split(self.q(query)), self.split(self.k(context)),\n                         self.split(self.v(context)), allowed)\n        b, _, t, _ = z.shape\n        return self.out(z.transpose(1, 2).contiguous().reshape(b, t, -1)), w\n\ndef make_ffn(d=D, hidden=DFF):\n    return nn.Sequential(nn.Linear(d, hidden), nn.ReLU(), nn.Linear(hidden, d))\n\nclass EncoderBlock(nn.Module):\n    def __init__(self, p=0.1):\n        super().__init__()\n        self.attn, self.ff = MultiHeadAttention(), make_ffn()\n        self.n1, self.n2, self.drop = nn.LayerNorm(D), nn.LayerNorm(D), nn.Dropout(p)\n\n    def forward(self, x, allowed):\n        u, _ = self.attn(x, x, allowed)\n        x = self.n1(x + self.drop(u))\n        return self.n2(x + self.drop(self.ff(x)))\n\nclass DecoderBlock(nn.Module):\n    def __init__(self, p=0.1):\n        super().__init__()\n        self.self_attn, self.cross_attn, self.ff = MultiHeadAttention(), MultiHeadAttention(), make_ffn()\n        self.n1, self.n2, self.n3 = [nn.LayerNorm(D) for _ in range(3)]\n        self.drop = nn.Dropout(p)\n\n    def forward(self, x, memory, tgt_allowed, src_allowed):\n        u, _ = self.self_attn(x, x, tgt_allowed)\n        x = self.n1(x + self.drop(u))\n        u, _ = self.cross_attn(x, memory, src_allowed)\n        x = self.n2(x + self.drop(u))\n        return self.n3(x + self.drop(self.ff(x)))\n\nclass TinyTransformer(nn.Module):\n    def __init__(self, layers=2, p=0.1):\n        super().__init__()\n        self.embedding = nn.Embedding(V, D, padding_idx=PAD)\n        self.position, self.input_drop = PositionEncoding(D), nn.Dropout(p)\n        self.encoders = nn.ModuleList([EncoderBlock(p) for _ in range(layers)])\n        self.decoders = nn.ModuleList([DecoderBlock(p) for _ in range(layers)])\n        self.lm_head = nn.Linear(D, V)\n\n    def embed(self, ids):\n        return self.input_drop(self.position(self.embedding(ids) * math.sqrt(D)))\n\n    def encode(self, source):\n        x = self.embed(source)\n        for layer in self.encoders:\n            x = layer(x, key_mask(source))\n        return x\n\n    def decode(self, target_in, memory, source):\n        x = self.embed(target_in)\n        allowed = key_mask(target_in) & causal_mask(target_in.size(1))\n        for layer in self.decoders:\n            x = layer(x, memory, allowed, key_mask(source))\n        return self.lm_head(x)\n\n    def forward(self, source, target_in):\n        return self.decode(target_in, self.encode(source), source)",
        },
        ArticleBlock::Code {
            lang: "python",
            code: "# Teacher forcing + 250-step Adam copy training\ntarget = src.clone()\ntarget_in = torch.cat([torch.full((src.size(0), 1), BOS), target[:, :-1]], dim=1)\nmodel = TinyTransformer()\ncriterion = nn.CrossEntropyLoss(ignore_index=PAD)\noptimizer = torch.optim.Adam(model.parameters(), lr=0.003)\n\nmodel.train()\nfor step in range(250):\n    optimizer.zero_grad(set_to_none=True)\n    loss = criterion(model(src, target_in).reshape(-1, V), target.reshape(-1))\n    loss.backward()\n    torch.nn.utils.clip_grad_norm_(model.parameters(), max_norm=1.0)\n    optimizer.step()\nprint(\"Final training loss:\", round(loss.item(), 4))  # ~0.0065\n\n# Greedy generation & silent-bug checks\n@torch.no_grad()\ndef generate_one(model, source, max_new_tokens=10):\n    model.eval()\n    memory, gen = model.encode(source), torch.tensor([[BOS]])\n    for _ in range(max_new_tokens):\n        logits = model.decode(gen, memory, source)[:, -1, :]\n        logits[:, [PAD, BOS, UNK, MASK, SEP]] = float(\"-inf\")\n        nxt = logits.argmax(dim=-1, keepdim=True)\n        gen = torch.cat([gen, nxt], dim=1)\n        if nxt.item() == EOS:\n            break\n    return [words[i] for i in gen[0].tolist()]\n\nprint(\"Row 0:\", generate_one(model, src[0:1]))  # ['<bos>', 'red', 'running', 'shoes', '<eos>']\nprint(\"Row 1:\", generate_one(model, src[1:2]))  # ['<bos>', 'blue', 'boots', '<eos>']\n\n# 1) Causal leakage check  2) Padding invariance check\nwith torch.no_grad():\n    base = model(src, target_in)\n    pert = target_in.clone(); pert[:, -1] = vocab[\"boots\"]\n    assert torch.allclose(base[:, :-1], model(src, pert)[:, :-1], atol=1e-5)\n    ext = torch.cat([src, torch.full((2, 2), PAD)], dim=1)\n    assert torch.allclose(model.encode(src)[src_valid], model.encode(ext)[:, :4][src_valid], atol=1e-5)",
        },
        ArticleBlock::Bullets(&[
            (
                "Causal Leakage Check",
                "With dropout off, overwrite the final token of target_in and re-run the model. Every earlier logit [:, :-1] must stay identical within 1e-5.",
            ),
            (
                "Padding Invariance Check",
                "Append two extra <pad> columns to src and re-encode. Every valid token's encoder output must remain unchanged within 1e-5.",
            ),
            (
                "All-Masked Row Guard",
                "If a query row has zero visible keys, softmax([-inf, -inf, ...]) produces NaN. Assert every query sees at least one key.",
            ),
            (
                "Two Different Softmaxes",
                "Attention softmax normalizes over key positions (S); output softmax normalizes over the vocabulary (V) — and CrossEntropyLoss expects raw logits, not probabilities.",
            ),
        ]),
        ArticleBlock::Heading("6. KV Caching & Connecting the Components to Search"),
        ArticleBlock::Paragraph(
            "Training scores all target positions in parallel, but autoregressive generation runs one token at a time. Because previous tokens never change their projected keys or values in causal attention, a **KV cache** appends `(k_t, v_t)` once per step instead of re-projecting the whole prefix — while explicit attention weight storage still scales quadratically as `O(B · H · n²)`. And those exact same encoder blocks power both halves of modern neural search: a **bi-encoder** (offline pooled document vectors) and a **cross-encoder** (`<bos> query <sep> doc <eos>` joint scoring):",
        ),
        ArticleBlock::TransformerArchDiagram(ArchFocus::CacheAndSearch),
        ArticleBlock::Code {
            lang: "python",
            code: "# Incremental KV cache equivalence check\nstream = torch.randn(1, 5, D)\ncq, ck, cv = [nn.Linear(D, D, bias=False) for _ in range(3)]\nwith torch.no_grad():\n    full, _ = attention(cq(stream), ck(stream), cv(stream), torch.ones(5, 5, dtype=torch.bool).tril())\n    ks, vs, outs = [], [], []\n    for t in range(stream.size(1)):\n        cur = stream[:, t : t + 1]\n        ks.append(ck(cur)); vs.append(cv(cur))\n        z, _ = attention(cq(cur), torch.cat(ks, dim=1), torch.cat(vs, dim=1))\n        outs.append(z)\n    assert torch.allclose(torch.cat(outs, dim=1), full, atol=1e-6)\n\n# Search data flow (bi-encoder pooling + cross-encoder joint score)\ndef mean_pool(states, ids):\n    keep = (ids >= 6).unsqueeze(-1)  # exclude <pad> and special tokens\n    return (states * keep).sum(1) / keep.sum(1)\n\nwith torch.no_grad():\n    q_ids, d_ids = batch_ids([\"red shoes\"]), batch_ids([\"red running shoes\", \"blue boots\"])\n    q_vec = F.normalize(mean_pool(model.encode(q_ids), q_ids), dim=-1)\n    d_vecs = F.normalize(mean_pool(model.encode(d_ids), d_ids), dim=-1)\n    print(\"Bi-encoder similarities (illustrative):\", q_vec @ d_vecs.T)\n\n    pair = torch.tensor([[BOS] + tokenize(\"red shoes\") + [SEP] + tokenize(\"red running shoes\") + [EOS]])\n    print(\"Cross-encoder score (untrained):\", nn.Linear(D, 1)(model.encode(pair)[:, 0]).item())",
        },
    ],
    references: &[
        ArticleReference {
            label: "Vaswani et al. (2017)",
            detail: "Attention Is All You Need — NeurIPS 2017 (arXiv:1706.03762)",
            url: "https://arxiv.org/abs/1706.03762",
        },
        ArticleReference {
            label: "Harvard NLP — Alexander Rush et al.",
            detail: "The Annotated Transformer — line-by-line PyTorch architecture walkthrough",
            url: "https://nlp.seas.harvard.edu/annotated-transformer/",
        },
        ArticleReference {
            label: "Jay Alammar",
            detail: "The Illustrated Transformer — visual guide to self-attention and Q/K/V",
            url: "https://jalammar.github.io/illustrated-transformer/",
        },
    ],
},
BlogPost {
    slug: "why-python-is-slower-than-rust",
    date: "Dec 2026",
    year: "2026",
    topic: "Search & Rust Systems",
    read_time: "9 min read",
    title: "Why Python Is Slower Than Rust (Visualized)",
    subtitle: "An interactive look under the hood — comparing interpreted dynamic lookups, pointer-chasing heap objects, and the GIL against native LLVM machine code, flat memory layouts, and fearless concurrency.",
    tags: &[
        "Rust",
        "Python",
        "Performance",
        "Memory Layout",
        "LLVM",
        "Concurrency",
    ],
    blocks: &[
        ArticleBlock::Paragraph(
            "Everyone knows Rust is faster than Python — usually by an order of magnitude or two on CPU-bound code. Yet most explanations stop at a slogan like 'compiled beats interpreted' and leave it there. When you actually run high-throughput services in both languages, the gap feels much more mechanical and concrete. It is rarely one magic optimization; it is a stack of tiny runtime taxes that Python pays on every line, every object allocation, and every worker process — taxes that Rust pushes all the way out to compile time.",
        ),
        ArticleBlock::Paragraph(
            "Inspired by the crisp interactive diagrams in [PlanetScale's Go vs. Rust](https://planetscale.com/blog/go-vs-rust), below are two live SVG visuals walking through the real work your CPU and memory controller perform for the exact same task in Python versus Rust, followed by the architecture trade-offs that actually matter when you run them in production.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "Python vs. Rust Field Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Execution Model",
                    before: "Bytecode interpreter loop",
                    after: "Native LLVM machine code",
                    delta: "Zero dispatch overhead",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Type Checking",
                    before: "Runtime lookup every call",
                    after: "Verified once at compile time",
                    delta: "Static offsets & unboxed math",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Memory Layout",
                    before: "List of pointers → heap objects",
                    after: "Flat contiguous Vec<T>",
                    delta: "Cache-line friendly scans",
                    tone: MetricTone::Accent,
                },
                NotebookComparison {
                    label: "Parallel CPU Work",
                    before: "GIL + multi-process workers",
                    after: "Shared-memory OS/async threads",
                    delta: "Lower RAM & zero IPC copy",
                    tone: MetricTone::Signal,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Nuance · Python Isn't Slow When It Delegates to Native Code",
                body: "Libraries like NumPy, Polars, PyTorch, and ONNX Runtime feel fast because Python only orchestrates the call while C, C++, or Rust loops execute over contiguous buffers underneath. Python hurts most in request-path glue logic, per-item loops, dynamic dict transforms, and high-concurrency serving.",
                link: Some((
                    "Inspiration: PlanetScale — Go vs. Rust ↗",
                    "https://planetscale.com/blog/go-vs-rust",
                )),
            }],
            sticky_notes: &[],
        },
        ArticleBlock::Heading("1. Every Line Pays a Lookup Tax: `user.age + 1`"),
        ArticleBlock::Paragraph(
            "Take an innocent expression like `user.age + 1`. In your head, that looks like one tiny unit of work: read a number and add one. Because Python is dynamically typed and preserves full runtime flexibility — attributes can be added, deleted, monkey-patched, or overridden by properties at any moment — the interpreter cannot assume `user` always has the same memory shape or that `age` is always an integer.",
        ),
        ArticleBlock::Paragraph(
            "Every time that line executes, Python's bytecode loop has to fetch and decode the next instruction, resolve `age` on the object (checking class descriptors and instance storage, even with modern adaptive inline caches speeding up common cases), inspect the runtime types on both sides of `+`, unbox the underlying integer payloads, perform the addition, and then allocate or fetch a boxed integer object on the heap while updating reference counts. In a tight loop over thousands of items, all that bookkeeping dwarfs the addition itself.",
        ),
        ArticleBlock::Paragraph(
            "In Rust, every bit of that discovery happens once when you compile. The compiler already knows `user` is a `User` struct, `age` sits at a fixed byte offset, and `+` is plain integer addition — so LLVM emits roughly a single load and `add` instruction with zero heap allocations and zero dispatch loop. Watch how many operations finish in the exact same time window:",
        ),
        ArticleBlock::CpuExecutionRaceSketch,
        ArticleBlock::Code {
            lang: "rust",
            code: "struct User {\n    age: u32,\n}\n\nfn next_age(user: &User) -> u32 {\n    user.age + 1 // compiles to a single load + add instruction\n}",
        },
        ArticleBlock::Heading("2. Pointer Chasing vs. Flat Contiguous Memory"),
        ArticleBlock::Paragraph(
            "Even if you magically erased all bytecode dispatch overhead, Python and Rust still arrange data completely differently in RAM — and on modern hardware, memory access patterns often matter more than raw instruction counts. A Python `list` of user objects does not pack those objects side by side. It stores an array of pointers whose targets live wherever the allocator happened to place them on the heap. Worse, every single value carries header metadata: a reference count, a type pointer, and object dictionary or slot overhead just to represent a tiny integer.",
        ),
        ArticleBlock::Paragraph(
            "Modern CPUs never fetch a single byte from main memory at a time; they pull fixed-width cache lines (typically 64 bytes) into fast L1 cache. When Rust iterates over a `Vec<User>`, neighboring structs sit right next to each other in memory, so fetching the first user brings the next several along for free, and the CPU's hardware prefetcher predicts the linear stride effortlessly. When Python walks a list of objects, every hop can jump to a cold address on a different cache line or memory page, leaving the CPU sitting idle waiting on RAM. That difference compounds dramatically as soon as your working set outgrows L1/L2 cache.",
        ),
        ArticleBlock::MemoryLayoutRaceSketch,
        ArticleBlock::Heading("3. Compile-Time Work vs. Runtime Work"),
        ArticleBlock::Paragraph(
            "It helps to think of Python and Rust not as 'bad vs. good', but as choosing completely different moments to pay the complexity bill. Python refuses to make you wait for a compiler or satisfy a borrow checker: you edit a file, run it, and iterate in seconds. That freedom is why Python dominates prototyping, notebooks, and data exploration. The catch is that production traffic pays the runtime flexibility bill forever, on every request.",
        ),
        ArticleBlock::Paragraph(
            "Rust flips that bargain. You pay slower builds up front in exchange for dramatically cheaper execution later. Before a Rust binary ever serves a request, `rustc` verifies types, traits, lifetimes, and ownership rules, monomorphizes generic code into specialized layouts, and hands clean intermediate representation to LLVM. Release builds (`opt-level = 3`, Fat LTO) then run deep optimizations — inlining across crate boundaries, eliminating dead branches and redundant bounds checks, and auto-vectorizing tight loops into SIMD instructions. You wait once in CI so every production pod stops rediscovering the same facts millions of times a day.",
        ),
        ArticleBlock::Code {
            lang: "shellsession",
            code: "$ cargo build --release\n   Compiling service v0.1.0\n    Finished `release` profile [optimized] target(s)\n# Type checks, borrow checks, inlining & LLVM passes paid once at build time",
        },
        ArticleBlock::Heading("4. Why Memory & Concurrency Multiply the Gap"),
        ArticleBlock::Paragraph(
            "In real backend services, raw single-threaded speed is only half the story. The other half hits your cloud bill through concurrency and memory. Even with `async`/`await` frameworks like FastAPI, the Global Interpreter Lock (GIL) prevents multiple threads in one process from running Python bytecode on multiple CPU cores at the same time. The moment request handlers do non-trivial CPU work — parsing large payloads, ranking candidates, running custom transforms — async I/O starts queuing behind whatever thread currently holds the GIL.",
        ),
        ArticleBlock::Paragraph(
            "The standard workaround is running multiple worker processes per container. That restores multi-core throughput, but at a steep memory tax: every worker duplicates the Python interpreter, imported libraries, model metadata, and pod-local caches in RAM. In Rust, a single multithreaded process shares read-only state safely across every core through `Arc<T>`, frees memory deterministically via RAII drops instead of periodic tracing GC pauses, and needs zero inter-process copying to share caches. In practice, that is why teams frequently see larger savings in RAM and container count than even in median latency.",
        ),
        ArticleBlock::Bullets(&[
            (
                "No Interpreter Overhead",
                "Rust emits native machine code with zero bytecode fetch-decode-dispatch loop per operation.",
            ),
            (
                "Predictable Tail Latency",
                "Deterministic drop semantics (RAII) replace tracing GC pauses and reference-count traffic across shared objects.",
            ),
            (
                "Leaner Containers",
                "One Rust binary replaces multiple Python workers, unlocking CPU-focused node shapes with far less idle RAM.",
            ),
            (
                "Use Both Intentionally",
                "Keep Python for rapid ML experimentation, notebooks, and training pipelines — move hot online serving loops to Rust when latency or compute cost starts compounding.",
            ),
        ]),
    ],
    references: &[],
},
BlogPost {
    slug: "rust-never-type-stabilized",
    date: "Nov 2026",
    year: "2026",
    topic: "Rust Language",
    read_time: "7 min read",
    title: "Rust's Never Type (!) Is Finally Stable",
    subtitle: "A practical look at Rust 1.100's stabilization of the ! primitive — uninhabited types, seamless control-flow coercions, replacing Infallible in Result<T, !>, and trait impls on &!.",
    tags: &[
        "Rust",
        "Never Type",
        "Type System",
        "Infallible",
        "Rust 1.100",
    ],
    blocks: &[
        ArticleBlock::Paragraph(
            "After nearly a decade of RFCs, compiler experiments, and subtle fallback edge cases, Rust 1.100 finally stabilized the `never` primitive type (`!`). People sometimes assume stabilizing a single punctuation mark should have been trivial — yet getting `!` right required untangling how type inference chooses defaults when a diverging expression leaves a generic type parameter unconstrained, so existing crates wouldn't silently break trait resolution. Credit to [Rares Asaftei's write-up](https://asaft.dev/blog/never-type-stable/) for the inspiration to pull together my own notes on why this tiny type makes everyday Rust cleaner.",
        ),
        ArticleBlock::Paragraph(
            "If you want to try the examples locally, make sure you are on the latest stable toolchain:",
        ),
        ArticleBlock::Code {
            lang: "shellsession",
            code: "$ rustup update stable\n$ rustc --version\nrustc 1.100.0",
        },
        ArticleBlock::FieldNotes {
            stamp: "Never Type Field Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Uninhabited Error Marker",
                    before: "enum Infallible {}",
                    after: "! (with Infallible = !)",
                    delta: "Canonical primitive",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Diverging Expressions",
                    before: "return / panic! / break",
                    after: "Coerces cleanly to any T",
                    delta: "Zero dummy branches",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Dead Branch Elimination",
                    before: "Match unreachable Err arms",
                    after: "Static unreachability proof",
                    delta: "Cleaner generic signatures",
                    tone: MetricTone::Accent,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Key Takeaway · Zero-Value Type With Infinite Flexibility",
                body: "Because no value of type `!` can ever be constructed at runtime, a computation typed as `!` can never return normally — which lets the compiler coerce it safely into whatever concrete type the surrounding expression expects.",
                link: Some((
                    "Rust Docs: Primitive Type never (!) ↗",
                    "https://doc.rust-lang.org/std/primitive.never.html",
                )),
            }],
            sticky_notes: &[],
        },
        ArticleBlock::Heading("1. What is the `never` type?"),
        ArticleBlock::Paragraph(
            "A clean mental model is to count how many distinct runtime values each type can hold. The unit type `()` has exactly one value, `bool` has two, `u8` has 256, and `!` — Rust's bottom (uninhabited) type — has zero. You can name it in a signature, put it inside a `Result<T, !>`, or reason about it in the compiler, but no valid expression can ever hand back an instance of `!`.",
        ),
        ArticleBlock::Paragraph(
            "According to [the never type documentation](https://doc.rust-lang.org/std/primitive.never.html), any expression that diverges instead of producing a normal value — such as `panic!()`, `return`, `continue`, `break`, or an infinite `loop {}` — has type `!`. That lets functions state an ironclad promise directly in their signature: 'if this returns normally, something impossible just happened.'",
        ),
        ArticleBlock::Paragraph(
            "Because no value of `!` can ever exist, `!` coerces implicitly to every other type `T`. In logic this is the principle of explosion: once a branch is guaranteed never to finish, pretending it yields a `u16`, a `String`, or a custom struct is completely sound. That exact rule is why mixed control flow inside `match` arms type-checks cleanly without inventing dummy placeholder return values:",
        ),
        ArticleBlock::Code {
            lang: "rust",
            code: "let port: u16 = match env_port {\n    Ok(raw) => raw.parse()?,\n    Err(_) => return Err(ConfigError::MissingPort), // diverges as `!`, coerces to `u16`\n};",
        },
        ArticleBlock::Heading("2. Infallible APIs & `Result<T, !>`"),
        ArticleBlock::Paragraph(
            "Before `!` reached stable, generic Rust APIs still needed a way to satisfy associated error types when an operation could never fail — think parsing a string into a plain wrapper type with `FromStr`, or implementing `TryFrom` for a lossless widening conversion. The standard library filled that gap with [std::convert::Infallible](https://doc.rust-lang.org/std/convert/enum.Infallible.html), an empty `enum` with zero variants.",
        ),
        ArticleBlock::Paragraph(
            "It worked conceptually, yet it remained a second-class citizen: unlike `!`, `Infallible` didn't carry built-in coercion powers, and splitting the ecosystem between `Infallible` and nightly `!` caused awkward friction in generic bounds. With `!` stabilized, `std::convert::Infallible` becomes a simple alias (`pub type Infallible = !;`). Existing libraries keep compiling untouched, while new code can express non-failing contracts directly with `Result<T, !>` and let callers prove at compile time that the `Err` branch cannot happen:",
        ),
        ArticleBlock::Code {
            lang: "rust",
            code: "impl std::str::FromStr for ExactName {\n    type Err = !;\n\n    fn from_str(s: &str) -> Result<Self, !> {\n        Ok(Self(s.to_owned()))\n    }\n}",
        },
        ArticleBlock::Heading("3. Traits on `!` and `self: &!`"),
        ArticleBlock::Paragraph(
            "One surprising corner that catches almost every experienced Rust engineer off guard is implementing methods or traits for `!` whose methods take `&self` (meaning `self: &!`). At first glance, dereferencing `&!` looks terrifying — surely `*self` tries to conjure an impossible value out of thin air?",
        ),
        ArticleBlock::Paragraph(
            "The trick is realizing that in safe Rust, constructing an `&!` reference is just as impossible as constructing a `!` value. You can only borrow something that already exists in memory, so any call to `describe(&never_val)` is statically unreachable too. Inside `match *self {}`, zero match arms satisfy exhaustiveness because the compiler proves execution can never arrive there. (By contrast, fabricating an `&!` with `unsafe` pointer casting is instant undefined behavior — the soundness guarantee holds strictly for valid references.)",
        ),
        ArticleBlock::Paragraph(
            "Having standard trait impls on `!` makes generic combinators, error formatters, and macro-generated wrappers much cleaner: you no longer have to exclude `!` or write special-case adapters whenever a generic parameter happens to be instantiated as 'cannot fail':",
        ),
        ArticleBlock::Code {
            lang: "rust",
            code: "trait Describe {\n    fn describe(&self) -> &'static str;\n}\n\nimpl Describe for ! {\n    fn describe(&self) -> &'static str {\n        match *self {} // zero arms needed — statically unreachable\n    }\n}",
        },
        ArticleBlock::Heading("4. Why It Matters in Practice"),
        ArticleBlock::Paragraph(
            "You don't need to launch a repo-wide refactor replacing every `Infallible` tomorrow — because `pub type Infallible = !;`, both names refer to the exact same type under the hood. Where `!` shines immediately is in new public signatures, generic trait impls that bridge infallible and fallible adapters, and refactoring away `unreachable!()` panics that only existed because the compiler couldn't previously see that an error variant was uninhabited.",
        ),
        ArticleBlock::Bullets(&[
            (
                "Self-Documenting Signatures",
                "Returning `Result<T, !>` or `-> !` communicates directly in the type signature that a branch cannot fail or never returns.",
            ),
            (
                "Seamless Fallback From Infallible",
                "Keeping `pub type Infallible = !;` preserves backward compatibility across crates while unifying everything onto one canonical type.",
            ),
            (
                "Empty-Match Ergonomics",
                "Matching directly on unreachable variants needs zero runtime branches or `unreachable!()` panics once the type system knows a variant is `!`.",
            ),
            (
                "Compiler Optimizations",
                "Uninhabited enum variants let LLVM eliminate impossible tags and error paths completely during release builds.",
            ),
        ]),
    ],
    references: &[],
},
BlogPost {
    slug: "fastapi-to-rust-semantic-search",
    date: "Oct 2026",
    year: "2026",
    topic: "Search & Rust Systems",
    read_time: "10 min read",
    title: "Migrating Semantic Search from FastAPI to Rust (Axum)",
    subtitle: "A practical walkthrough of how to migrate a live Python semantic search stack to a hexagonal Rust monolith — covering vertical-slice porting, bulkhead connection pools, async-safe inference, and safe production cutover.",
    tags: &[
        "Rust",
        "Axum",
        "FastAPI",
        "Hexagonal Architecture",
        "Bulkhead Pools",
        "ARM / Titanium",
        "ONNX",
        "Migration Playbook",
    ],
    blocks: &[
        ArticleBlock::Paragraph(
            "FastAPI is genuinely great for getting a semantic search and ranking pipeline into production quickly. You get clean Pydantic validation, approachable async syntax, and direct access to the Python ML ecosystem. Day-two scale, though, exposes the quiet compounding tax of running a multi-stage pipeline as separate Python microservices: duplicated interpreter memory across worker processes, repeated JSON serialization between internal stages, GIL contention when CPU scoring overlaps I/O, and fragile tail latency during traffic spikes.",
        ),
        ArticleBlock::Paragraph(
            "When we set out to migrate a live semantic search system from FastAPI to Rust (Axum), the hardest part was never Rust syntax or lifetimes — it was changing the architecture in flight while keeping ranking parity intact and serving live traffic without drama. One lesson learned early: before rewriting a single endpoint, evaluate newer ARM-based cloud VMs such as [Google Cloud Titanium](https://cloud.google.com/titanium). Moving the existing Python stack onto better hardware bought immediate latency headroom and breathing room to design the Rust migration thoughtfully instead of rushing under fire.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "Architecture Field Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Service Topology",
                    before: "Separate Python HTTP services",
                    after: "Single hexagonal Rust binary",
                    delta: "Zero internal HTTP hops",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Async Connection Pools",
                    before: "Shared multiplexed clients",
                    after: "Per-workload bulkheads",
                    delta: "No head-of-line blocking",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Hot-Path Data Model",
                    before: "Per-request DataFrames",
                    after: "Native structs & slices + LTO",
                    delta: "Lower memory & FFI churn",
                    tone: MetricTone::Accent,
                },
                NotebookComparison {
                    label: "Model Inference Scheduling",
                    before: "Blocking on async workers",
                    after: "Session pool + spawn_blocking",
                    delta: "Unblocked async I/O",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Compute & Node Shape",
                    before: "Legacy x86 + memory-heavy nodes",
                    after: "ARM Titanium + CPU-focused nodes",
                    delta: "Leaner cloud footprint",
                    tone: MetricTone::Accent,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Step 0 · Evaluate Hardware Before Rewriting Application Code",
                body: "Before touching a single endpoint, look closely at your compute generation. Evaluating newer ARM-based cloud VMs with hardware-offloaded networking and I/O (such as Google Cloud Titanium) can unlock substantial latency and efficiency gains on your existing Python service while buying breathing room for the rewrite.",
                link: Some((
                    "Reference: Google Cloud Titanium ↗",
                    "https://cloud.google.com/titanium",
                )),
            }],
            sticky_notes: &[],
        },
        ArticleBlock::Heading("1. Don't Transliterate — Port in Vertical Slices"),
        ArticleBlock::Paragraph(
            "The fastest way to make a Python-to-Rust migration miserable is translating files one by one. Python codebases naturally lean on loosely typed dictionaries passed across helpers, implicit defaults, and shared mutable objects. If you mirror those patterns literally in Rust, you end up wrapping everything in `Arc<Mutex<HashMap<String, Value>>>` — fighting the borrow checker every afternoon while giving up the compile-time guarantees that made Rust worth adopting in the first place.",
        ),
        ArticleBlock::Paragraph(
            "Instead, we migrated in vertical slices. For each slice, take one coherent stage or request path, lock down its observable input/output contract, model the data with strict domain structs and typed errors, and wire it straight through real production adapters rather than long-lived stubs. Once that slice passes parity checks against the FastAPI baseline — including edge cases like empty results, timeouts, and missing metadata — you move on to the next slice. That keeps momentum visible, catches contract mismatches early, and ensures the Rust codebase reads like idiomatic Rust from day one.",
        ),
        ArticleBlock::Heading("2. Collapsing Microservices into a Hexagonal Monolith"),
        ArticleBlock::Paragraph(
            "Many search teams split query understanding, multi-tier retrieval, metadata hydration, and learning-to-rank reranking into separate microservices so teams can reason about each stage independently. In Python, that organizational clarity comes with a steep runtime bill: every stage hop adds network round-trip latency, service-mesh proxy overhead, repeated auth checks, JSON encoding/decoding, and multi-repo deployment coordination. When we moved to Rust, we didn't want three slightly faster microservices still chatting over HTTP — we wanted one modular binary where stages pass typed structs directly in memory.",
        ),
        ArticleBlock::Paragraph(
            "Follow a single request moving through the architecture below: it enters through the thin `api` layer, runs orchestration inside `domain`, fans out concurrently across isolated bulkhead pools inside `infra` (recall, metadata, LTR scoring, and rerank cache), and returns inward with zero internal HTTP hops:",
        ),
        ArticleBlock::HexagonalSketch,
        ArticleBlock::Paragraph(
            "The classic fear with a monolith is accidental coupling — six months later, a deadline tempts someone into importing a Redis client directly inside ranking logic. Hexagonal architecture backed by Cargo workspace crates prevents that drift at compile time because dependencies only ever flow inward (`api` → `domain` ← `infra`):",
        ),
        ArticleBlock::Bullets(&[
            (
                "domain",
                "Owns business types, orchestration logic, typed errors, and async port traits — completely unaware of HTTP clients, caches, or databases.",
            ),
            (
                "infra",
                "Implements those domain ports and keeps wire-format JSON, database rows, and SDK clients strictly isolated at the edges.",
            ),
            (
                "api",
                "Stays paper-thin: validate request DTOs, invoke a domain service, and map typed outputs back into the API contract — with zero unwrap() or expect() on request paths.",
            ),
            (
                "Observability",
                "Keeps microservice-clear visibility: distinct OpenTelemetry span prefixes per logical stage (query parsing, recall, reranking, and downstream I/O) preserve readable trace waterfalls inside one process.",
            ),
        ]),
        ArticleBlock::Paragraph(
            "When laying out a hexagonal Rust web service on disk, there are two main structural approaches documented in [Bulletproof Rust Web](https://gruberb.github.io/bulletproof-rust-web/project-structure.html): a single-crate layout (modules under `src/`) for small-to-medium apps, and a Cargo workspace layout (separate crates under `crates/`) for larger codebases. We went with the workspace (multi-crate) layout:",
        ),
        ArticleBlock::WorkspaceLayoutSketch,
        ArticleBlock::Code {
            lang: "toml",
            code: "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n\n[profile.release]\nopt-level = 3\nlto = \"fat\"\ncodegen-units = 1",
        },
        ArticleBlock::FieldNotes {
            stamp: "Hexagonal Layout & Compile-Time Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Single-Crate Layout",
                    before: "All layers under one src/ crate",
                    after: "Simple setup, whole-crate rebuilds",
                    delta: "Best for small apps",
                    tone: MetricTone::Default,
                },
                NotebookComparison {
                    label: "Workspace Layout (crates/)",
                    before: "Convention-only boundaries",
                    after: "Per-layer crates + Cargo graph",
                    delta: "Faster incremental builds",
                    tone: MetricTone::Signal,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Why We Chose the Cargo Workspace Layout for a Large Service",
                body: "Rust compiles significantly slower than many languages because turning source code into a native binary runs through deep frontend checks and multi-tier LLVM optimization passes (four optimization levels, O0–O3, plus LTO) that lighter runtimes don't perform. In a large single-crate project, small edits trigger expensive recompilation across the entire crate. Splitting api, domain, infra, and shared into a Cargo workspace lets Cargo enforce architectural boundaries at compile time and cache unchanged crates — recompiling only the crate you touched and its dependents.",
                link: Some((
                    "Reference: Bulletproof Rust Web — Project Structure ↗",
                    "https://gruberb.github.io/bulletproof-rust-web/project-structure.html",
                )),
            }],
            sticky_notes: &[],
        },
        ArticleBlock::Heading("3. Isolating Workloads with Bulkheads & Async-Safe Inference"),
        ArticleBlock::Paragraph(
            "One of the sneakiest mistakes teams make after rewriting in Rust is assuming the language itself cures tail latency. It doesn't — if unrelated workloads share the same connection pool, queue, or executor thread, a slow neighbor will stall fast lookups just as reliably in Rust as it did in Python.",
        ),
        ArticleBlock::Paragraph(
            "Consider a multiplexed async cache or client connection. It is great at keeping socket counts low, until a single heavyweight batch metadata fetch saturates the pipe and head-of-line-blocks tiny, latency-sensitive ranking lookups sitting behind it. Giving each logical dependency its own dedicated bulkhead pool creates clear blast-radius walls: a spike or stall in one downstream service slows down only that branch while the rest of the pipeline keeps draining cleanly.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "Concurrency & Isolation Notes",
            comparisons: &[],
            callouts: &[NotebookCallout {
                style: CalloutStyle::PurpleDashed,
                title: "Why Per-Workload Bulkhead Pools?",
                body: "Multiplexed async connections return responses in order. If a small, latency-sensitive ranking lookup shares a connection pool with large batch metadata fetches, a single heavy payload can head-of-line-block tiny lookups behind it. Giving each logical dependency its own dedicated pool isolates tail latency cleanly.",
                link: None,
            }],
            sticky_notes: &[
                StickyNote {
                    tone: StickyTone::Yellow,
                    title: "Retrieval & Caching Hygiene",
                    items: &[
                        "Keep multi-tier recall fan-out concurrent AND order-preserving so merge/dedup parity stays deterministic",
                        "Start independent cache lookups early — overlapping them with retrieval rather than waiting sequentially",
                        "Use fast content hashing for cache freshness and flush updates via a bounded background writer that backs off under memory pressure",
                        "Cache deterministic query-parsing responses in a small pod-local LRU to skip redundant network hops",
                    ],
                },
                StickyNote {
                    tone: StickyTone::Pink,
                    title: "Keeping Async Workers Unblocked",
                    items: &[
                        "Never run CPU-heavy ONNX model scoring behind a single mutex on Tokio async workers — it starves network I/O tasks",
                        "Back each model branch with a small session pool and an admission semaphore",
                        "Offload synchronous Session::run calls via tokio::task::spawn_blocking with bounded per-session threads",
                    ],
                },
            ],
        },
        ArticleBlock::Heading("4. Replacing Hot-Path DataFrames with Native Structs & LTO"),
        ArticleBlock::Paragraph(
            "DataFrame libraries are unbeatable in offline analytics and batch training, where you transform millions of rows in one vectorized pass and schema setup costs disappear into noise. Online search serving is the exact opposite shape: each request typically touches a compact candidate cohort under heavy concurrency. Spinning up DataFrame schemas, allocating columnar buffers, looking up string column names, and crossing FFI boundaries on every query easily wastes more CPU than the actual ranking math.",
        ),
        ArticleBlock::Paragraph(
            "Modeling candidates, features, scores, and grouped results directly as typed Rust structs, borrowed slices, and single-pass iterators flips that cost curve. Hot data stays packed contiguously in cache lines, allocator churn drops sharply, and missing-field bugs turn into compile errors instead of runtime surprises. Pairing that data model with an aggressive release profile (`opt-level = 3`, `lto = \"fat\"`, `codegen-units = 1`) lets LLVM inline right across hexagonal crate boundaries and emit lean ARM machine code.",
        ),
        ArticleBlock::Heading("5. Parity Verification & Cold-Start Safety"),
        ArticleBlock::Paragraph(
            "Rewrites rarely fail on average happy-path requests; they fail on weird edge cases and sudden autoscaling surges. Before shifting production traffic onto the new binary, invest in two unglamorous safeguards: proving deep behavioral equivalence against the FastAPI baseline, and verifying that pods boot cleanly when dozens scale up at once.",
        ),
        ArticleBlock::Paragraph(
            "Checking HTTP 200 status codes tells you almost nothing about search quality. Our automated parity comparator replayed curated query sets side by side against both services, diffing ranked item order, tie-breaking, missing-attribute defaults, response envelopes, and structured stage logs. Meanwhile, on the operations side, we noticed that rapid scale-outs can crash-loop fast-starting Rust binaries if they reach out to the network before the service-mesh proxy or cloud metadata server finishes initializing. Adding a bounded startup readiness wait costs a moment on cold boot and completely eliminates surge-induced restart storms.",
        ),
        ArticleBlock::Code {
            lang: "shellsession",
            code: "$ cargo build --release --target aarch64-unknown-linux-gnu\n$ parity-diff --baseline https://fastapi.internal --candidate http://127.0.0.1:8080 --queries benchmarks/top_queries.jsonl",
        },
        ArticleBlock::Bullets(&[
            (
                "Automated Parity Checks",
                "Replay curated queries side-by-side against FastAPI and Rust, diffing ranked outputs, response envelopes, and structured stage logs before moving live traffic.",
            ),
            (
                "Scale-Out Startup Safety",
                "When many pods start together during spikes, racing ahead of the service-mesh proxy or cloud metadata server causes avoidable boot crashes. Holding startup until the proxy is ready — paired with a bounded metadata readiness wait — keeps autoscaling smooth.",
            ),
        ]),
        ArticleBlock::Heading("6. Right-Sizing GKE Compute & Node Capacity"),
        ArticleBlock::Paragraph(
            "One of the most overlooked wins after moving from Python to Rust doesn't live in `src/` at all — it lives in your Kubernetes node pools. Multi-worker Python deployments routinely force teams onto `standard` or `highmem` machine shapes just to stop worker processes from OOM-killing under peak load. A compiled Rust binary flips that resource ratio completely: CPU becomes the binding constraint while memory usage collapses to a small fraction of what Python needed.",
        ),
        ArticleBlock::Paragraph(
            "If you leave those lean Rust pods sitting on `standard` nodes, you keep paying for gigabytes of idle RAM every hour. Using the [GCP general-purpose pricing](https://cloud.google.com/products/compute/pricing/general-purpose) tiers as a guide, `highcpu` (~2 GB/vCPU) is the cheapest tier among `highcpu`, `standard` (~4 GB/vCPU), and `highmem`. For the exact same amount of vCPU compute, switching from `standard` to `highcpu` saves roughly 15% immediately with zero application changes. Just as important, avoid oversized nodes when your pods are small: right-sized smaller nodes bin-pack more cleanly, reduce stranded idle capacity overnight, give Cluster Autoscaler finer scale-down steps, and shrink the blast radius of every node upgrade.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "GKE Cost & Right-Sizing Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Same-vCPU Machine Shape",
                    before: "standard (~4 GB / vCPU)",
                    after: "highcpu (~2 GB / vCPU)",
                    delta: "~15% cheaper compute",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "General-Purpose Cost Tier",
                    before: "highmem > standard",
                    after: "highcpu (cheapest tier)",
                    delta: "Zero wasted RAM spend",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Per-Node Capacity Sizing",
                    before: "Oversized nodes per pool",
                    after: "Right-sized smaller nodes",
                    delta: "Tighter autoscaling & lower idle burn",
                    tone: MetricTone::Accent,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Cost Rule · Pair Rust's Low Memory Footprint with GKE high-CPU Nodes",
                body: "Among Google Cloud's general-purpose tiers (high-CPU, standard, and high-memory), high-CPU gives you the lowest cost per vCPU — about 15% less than standard for identical compute. Once Rust strips away Python's memory overhead, downsizing from standard to high-CPU and picking right-sized nodes locks in recurring infrastructure savings without touching application logic.",
                link: Some((
                    "Reference: GCP General-Purpose Pricing ↗",
                    "https://cloud.google.com/products/compute/pricing/general-purpose",
                )),
            }],
            sticky_notes: &[
                StickyNote {
                    tone: StickyTone::Yellow,
                    title: "Cost Outline: Picking the Tier",
                    items: &[
                        "high-CPU: Cheapest tier (~15% below standard for the same vCPU) — ideal default for memory-lean Rust services",
                        "standard: Balanced CPU-to-RAM ratio — only pay for it if in-process caches or models genuinely need the extra RAM",
                        "high-memory: Most expensive per vCPU — reserve strictly for memory-bound workloads, never web/search APIs",
                    ],
                },
                StickyNote {
                    tone: StickyTone::Pink,
                    title: "Right-Sizing Node Capacity",
                    items: &[
                        "Skip giant per-node machines when pods are small — oversized nodes strand idle capacity off-peak",
                        "Size nodes to fit a clean multiple of your pod requests + DaemonSet overhead so bin-packing stays tight",
                        "Smaller nodes give Cluster Autoscaler finer steps down at night and limit blast radius on upgrades",
                    ],
                },
            ],
        },
    ],
    references: &[],
},
BlogPost {
    slug: "gpu-reranker-async-writeback-caching",
    date: "Sep 2026",
    year: "2026",
    topic: "Performance & Reliability",
    read_time: "8 min read",
    title: "Taming GPU Reranker Tail-Latency Spikes with Async Write-Back Caching",
    subtitle: "How overlapping cache reads with retrieval, content-hash freshness checks, bounded async write-back, and leaner logging eliminate multi-second GPU tail spikes without sacrificing freshness.",
    tags: &[
        "GPU Inference",
        "Async Write-Back",
        "Redis",
        "XXH3",
        "Tail Latency",
        "Resilience",
    ],
    blocks: &[
        ArticleBlock::Paragraph(
            "Cross-encoder and relevance reranking models running on GPUs deliver a huge leap in search quality because they jointly attend to the query and each candidate document. The catch is that GPUs exhibit very different queuing behavior from stateless CPU services. On a CPU API, extra load degrades latency roughly linearly until cores saturate. On a GPU reranker, median latency can look totally calm right up until a sudden burst of high-fan-out queries pushes arrival rate past batch capacity — and then queuing delay spikes abruptly, sending tail latency into multi-second territory.",
        ),
        ArticleBlock::Paragraph(
            "Stack naive synchronous cache writes and verbose per-request payload logging on top of that, and the slow path begins amplifying itself right when concurrency peaks. Below is the caching and resilience design we built to keep GPU reranker tail latency flat by an order of magnitude while guaranteeing fresh scores and ensuring the cache itself can never become a new outage source.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "Architecture Field Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Cache Lookup Scheduling",
                    before: "Sequential wait after recall",
                    after: "Early read overlapping recall",
                    delta: "Hidden lookup latency",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Freshness Invalidation",
                    before: "Blind TTL or full re-score",
                    after: "Override → XXH3 content hash",
                    delta: "Misses-only GPU scoring",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Cache Persistence Path",
                    before: "Inline blocking Redis writes",
                    after: "Bounded async batch writer",
                    delta: "Zero write wait on response",
                    tone: MetricTone::Accent,
                },
                NotebookComparison {
                    label: "Cache Memory Safety",
                    before: "Unbounded write bursts",
                    after: "Memory watermark circuit breaker",
                    delta: "Prevents eviction storms",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Hot-Path Observability",
                    before: "Verbose payload dumps on INFO",
                    after: "Lean metrics + debug-guarded logs",
                    delta: "Removes serialization drag",
                    tone: MetricTone::Accent,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Golden Rule · The Cache Must Never Be a New Failure Mode",
                body: "Every cache read fails open directly to the GPU model, and every cache write happens asynchronously off the critical path. If the cache store slows down, fills up, or drops connections, user requests still return cleanly with zero error amplification.",
                link: None,
            }],
            sticky_notes: &[],
        },
        ArticleBlock::Heading("1. Overlap Cache Reads with Retrieval"),
        ArticleBlock::Paragraph(
            "A naive cache wrapper sits right in front of the GPU client: wait for retrieval to finish, hydrate candidate metadata, check Redis, and then forward the misses to the model. That looks clean in a diagram, yet it bolts an extra serial network round-trip onto every single request — making cold misses noticeably slower than they were before you added a cache.",
        ),
        ArticleBlock::Paragraph(
            "Instead, treat the normalized query itself as enough information to begin reading early. As soon as query parsing finishes, fire the Redis lookup concurrently alongside candidate retrieval and metadata hydration. By the time candidates arrive at the reranking stage, the cached relevance map is usually already sitting in memory waiting to be joined — hiding the cache lookup latency completely. Pair that early read with a tight timeout and fail-open fallback so a slow cache never delays a request longer than calling the GPU directly. Watch how hits bypass the GPU lane while misses return immediately and flush asynchronously:",
        ),
        ArticleBlock::AsyncCacheSketch,
        ArticleBlock::Heading("2. Score Only Stale or Missing Items with Content Hashing"),
        ArticleBlock::Paragraph(
            "Caching relevance scores runs straight into a classic freshness dilemma. Catalog items constantly change — titles get edited, specs get corrected, attributes shift. Setting a long blind TTL keeps hit rates high, but risks showing stale relevance rankings hours or days after an update. Setting a short TTL fixes staleness, yet constantly evicts unchanged items and sends pointless duplicate work straight back to the GPU queue.",
        ),
        ArticleBlock::Paragraph(
            "Storing a compact 64-bit content hash (`XXH3`) alongside each cached score breaks that trade-off cleanly. Computing `XXH3` over a candidate's normalized text and key attributes takes negligible CPU compared to a GPU forward pass, and lets every candidate flow through a deterministic four-step lookup ladder. One subtle detail worth remembering: include a model version identifier in the Redis key prefix so deploying a newly trained reranker never mixes old and new score distributions.",
        ),
        ArticleBlock::Bullets(&[
            (
                "Override First",
                "Check curated or manual relevance overrides before touching either the cache or the GPU so pinned business rules always take precedence.",
            ),
            (
                "XXH3 Freshness Match",
                "Compare the candidate's current text/attribute hash against the cached hash. Exact matches bypass the GPU completely; changed items are automatically treated as misses.",
            ),
            (
                "Misses-Only GPU Batch",
                "Send only uncached or hash-stale candidates to the GPU reranker, dramatically shrinking batch sizes and relieving GPU queue pressure during traffic bursts.",
            ),
            (
                "Order-Preserving Merge",
                "Stitch cached hits and freshly scored GPU misses back into the exact original candidate order so downstream ranking stages remain 100% deterministic.",
            ),
        ]),
        ArticleBlock::Heading("3. Push Writes Off the Critical Path with Backpressure"),
        ArticleBlock::Paragraph(
            "Once the GPU finishes scoring the misses, the user waiting on search results gains nothing from blocking while Redis persists those fresh scores. Worse, during a sudden traffic burst of unseen queries, inline writes hammer Redis right when the service is already at peak load — turning transient spikes into double bottlenecks.",
        ),
        ArticleBlock::Paragraph(
            "Handing freshly computed `(item, hash, score)` tuples into a bounded in-memory channel lets the request return immediately while a dedicated background task coalesces updates into pipelined `HSET` batches. Using a bounded channel with a drop-newest policy is deliberate: if Redis stalls or disconnects, dropping a few cache writes keeps pod memory flat instead of growing an unbounded backlog until the container OOM-kills. Inside the cache itself, two additional safeguards keep behavior calm over days of operation: jittered whole-day `EXPIRE NX` to prevent synchronized expiration cliffs, and a memory watermark circuit breaker with hysteresis so writes pause gracefully before eviction storms hit and don't flap rapidly around a single threshold.",
        ),
        ArticleBlock::Code {
            lang: "shellsession",
            code: "$ redis-cli --pipe # coalesced async write-back batch (off critical path)\nHSET rerank:query_hash item_42 \"score:xxh3_64\"\nEXPIRE rerank:query_hash 259200 NX # 3-day base + jitter prevents expiration cliffs",
        },
        ArticleBlock::FieldNotes {
            stamp: "Write-Back Safety Notes",
            comparisons: &[],
            callouts: &[NotebookCallout {
                style: CalloutStyle::PurpleDashed,
                title: "Why Jittered EXPIRE NX Matters",
                body: "Setting an identical TTL across thousands of keys written during a traffic surge creates synchronized expiration cliffs days later, causing a sudden thundering herd back onto the GPU. Combining HSET with jittered whole-day EXPIRE NX spreads expirations evenly across time without resetting active TTLs on every write.",
                link: None,
            }],
            sticky_notes: &[
                StickyNote {
                    tone: StickyTone::Yellow,
                    title: "Bounded Background Flushing",
                    items: &[
                        "Coalesce queued updates into pipelined HSET batches on a short flush cadence",
                        "Drop newest writes cleanly if the bounded channel fills up — never let memory grow unbounded",
                        "Gate reads and writes with independent runtime switches for safe dark launches",
                    ],
                },
                StickyNote {
                    tone: StickyTone::Pink,
                    title: "Memory Watermark Circuit Breaker",
                    items: &[
                        "Periodically sample Redis memory usage against maxmemory",
                        "Automatically pause background writes above a high-water threshold",
                        "Resume writes only once memory cools back below a lower hysteresis watermark",
                    ],
                },
            ],
        },
        ArticleBlock::Heading("4. Trim Logging Overhead & Ship Safely"),
        ArticleBlock::Paragraph(
            "One of the most surprising contributors to tail latency had nothing to do with the GPU or Redis at all — it was hot-path logging. Serializing large candidate lists and full model request/response payloads to structured JSON at `INFO` level quietly burns CPU, allocates temporary strings, saturates stdout buffers, and injects jitter right when traffic peaks.",
        ),
        ArticleBlock::Paragraph(
            "Moving verbose payload logs behind debug guards — while keeping lightweight structured counters for hit ratio, hash-staleness rate, miss batch size, dropped writes, and fallback count — immediately stripped away that hidden serialization drag. Finally, separating runtime feature gates for cache reads and cache writes made rollout boring in the best way: we turned on writes first in dark mode to observe memory growth and simulated hit ratio, confirmed Redis headroom under peak traffic, and then ramped cache reads gradually with zero risk to live search relevance.",
        ),
    ],
    references: &[],
},
BlogPost {
    slug: "low-latency-ltr-onnx-runtime",
    date: "Aug 2026",
    year: "2026",
    topic: "Search & Rust Systems",
    read_time: "8 min read",
    title: "Low-Latency Learning to Rank with ONNX Runtime",
    subtitle: "Moving gradient-boosted Learning-to-Rank inference off Python runtimes into a CPU-pinned ONNX session pool with flat feature tensors, non-blocking Tokio scheduling, and multi-branch A/B support.",
    tags: &[
        "Learning to Rank",
        "ONNX Runtime",
        "Rust",
        "Tokio",
        "Concurrency",
        "A/B Testing",
    ],
    blocks: &[
        ArticleBlock::Paragraph(
            "Training a gradient-boosted Learning-to-Rank (LTR) model in Python is wonderfully productive: notebooks, fast columnar libraries, and battle-tested boosting frameworks let ML teams iterate quickly. Serving that exact same model inside a high-concurrency online search path is a completely different game. At real request rates, GIL contention, per-request DataFrame construction, dynamic memory churn, and GC pauses quietly erode the latency budget long before the trees themselves finish evaluating.",
        ),
        ArticleBlock::Paragraph(
            "Exporting the trained ensemble to ONNX Runtime unlocks a big speedup — roughly 3× faster scoring with a fraction of the memory footprint — but simply swapping runtimes does not guarantee calm tail latency. Without careful concurrency scheduling and flat memory packing, an async server can actually feel worse under bursts than a synchronous baseline. Below are the patterns that turned ONNX LTR into a predictable, low-jitter ranking stage.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "Architecture Field Notes",
            comparisons: &[
                NotebookComparison {
                    label: "Inference Runtime",
                    before: "Python booster + DataFrames",
                    after: "Native ONNX Runtime (ort)",
                    delta: "~3× faster scoring",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Feature Packing",
                    before: "Columnar DataFrame per request",
                    after: "Flat contiguous Vec<f32> buffer",
                    delta: "Zero FFI & schema churn",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Async Concurrency",
                    before: "Single Mutex<Session> lock",
                    after: "Session pool + spawn_blocking",
                    delta: "No async I/O starvation",
                    tone: MetricTone::Accent,
                },
                NotebookComparison {
                    label: "Thread Topology",
                    before: "Default multi-thread per session",
                    after: "1 intra · 1 inter thread / session",
                    delta: "Zero CPU oversubscription",
                    tone: MetricTone::Signal,
                },
                NotebookComparison {
                    label: "Experiment Rollouts",
                    before: "Separate model deployments",
                    after: "In-process A/B branch registry",
                    delta: "Zero-hop model switching",
                    tone: MetricTone::Accent,
                },
            ],
            callouts: &[NotebookCallout {
                style: CalloutStyle::GreenCheck,
                title: "Key Insight · Small Online Batches Favor Concurrency Over Intra-Op Parallelism",
                body: "Online search ranking scores compact candidate cohorts per query under high RPS. Running one thread per ONNX session across a pool of sessions consistently beats letting a single session fan out across many cores — avoiding thread-pool contention and smoothing tail latency.",
                link: None,
            }],
            sticky_notes: &[],
        },
        ArticleBlock::Heading("1. Why a Single `Mutex<Session>` Breaks Async Servers"),
        ArticleBlock::Paragraph(
            "Almost everyone writes the first working prototype of ONNX in an async Rust server the same way: wrap a single `Session` inside a mutex, call `run()` inside the request handler, and watch local benchmarks fly. Under real concurrent traffic, two failure modes collide simultaneously and tail latency falls off a cliff.",
        ),
        ArticleBlock::Paragraph(
            "First, every incoming query lines up single-file behind the mutex even while extra CPU cores sit completely idle. Second — and far more damaging — synchronous C++ tree traversal blocks whichever Tokio async worker thread called it. That starved worker can no longer poll unrelated Redis sockets, downstream HTTP calls, or Kubernetes liveness probes. Under burst load, perfectly healthy network dependencies suddenly look like timeouts simply because the async executor is busy evaluating decision trees. Watch how separating admission control, blocking execution, and pooled sessions restores true parallel throughput:",
        ),
        ArticleBlock::OnnxPoolSketch,
        ArticleBlock::Heading("2. Session Pooling, Semaphore Admission & `spawn_blocking`"),
        ArticleBlock::Paragraph(
            "Keeping network I/O crisp while squeezing steady throughput out of every CPU core takes three small primitives working together: a pool of pre-warmed sessions, an async admission semaphore, and `tokio::task::spawn_blocking`. Drop any one of the three and a gap opens up. Without the pool, requests serialize. Without the semaphore, sudden bursts pile hundreds of tasks into Tokio's blocking pool and spike memory. Without `spawn_blocking`, tree math stalls async I/O workers.",
        ),
        ArticleBlock::Paragraph(
            "Just as crucial is thread sizing inside each ONNX session. By default, ONNX Runtime tries to parallelize work across many CPU cores per call. That is great for one giant offline batch on an idle machine, but disastrous on a container serving many small concurrent queries: `N` sessions each spawning `M` internal threads causes severe context-switch thrashing and Kubernetes CFS CPU throttling. Pinning every session to 1 intra-op and 1 inter-op thread lets concurrency happen cleanly at the request level instead. And be sure to return the checked-out session via a drop guard so an unexpected error never leaks capacity out of the pool:",
        ),
        ArticleBlock::Code {
            lang: "rust",
            code: "let _permit = branch.semaphore.acquire().await?;\nlet mut session = branch.pool.checkout().await;\n\nlet scores = tokio::task::spawn_blocking(move || {\n    let res = session.run(ort::inputs![\"features\" => tensor_view]?);\n    branch.pool.return_session(session);\n    res\n}).await??;",
        },
        ArticleBlock::Bullets(&[
            (
                "Per-Branch Session Pool",
                "Pre-warm a small pool of ONNX sessions sized to available CPU cores for each active model variant so concurrent requests score in parallel without lock contention.",
            ),
            (
                "Async Admission Semaphore",
                "Acquire a bounded permit asynchronously before checking out a session. Under bursts, waiting tasks suspend cheaply on the async runtime instead of spawning unbounded blocking threads.",
            ),
            (
                "tokio::task::spawn_blocking",
                "Hand the owned flat tensor buffer and checked-out session to spawn_blocking for Session::run, returning the session to the pool cleanly even if execution fails.",
            ),
            (
                "1 Intra / 1 Inter Thread",
                "Pin each ONNX session to 1 intra-op and 1 inter-op thread. Letting N concurrent sessions each spin up M internal worker threads causes severe context-switch thrashing on Kubernetes pods.",
            ),
        ]),
        ArticleBlock::Heading("3. Flat Typed Feature Matrices Over Per-Request DataFrames"),
        ArticleBlock::Paragraph(
            "Even with a properly pooled inference engine, constructing a DataFrame object for a compact candidate cohort on every query can quietly cost more CPU time than scoring the trees. Schema setup, string-keyed column hashing, null-bitmap bookkeeping, and scattered heap allocations burn cycles before ONNX Runtime ever sees a number.",
        ),
        ArticleBlock::Paragraph(
            "Separating the ranking stage into four clean interfaces — an orchestrator, a feature provider, a deterministic feature encoder, and a model executor — keeps the hot path lean and easy to test. The encoder writes every candidate's numerical and encoded categorical signals directly into a single pre-allocated row-major `Vec<f32>` of size `candidates × features`, then passes a zero-copy tensor view straight to ONNX Runtime. Locking feature index order with compile-time constants also prevents one of the nastiest silent ML bugs: accidentally swapping two columns and serving plausible-looking garbage scores.",
        ),
        ArticleBlock::FieldNotes {
            stamp: "Resilience & Parity Notes",
            comparisons: &[],
            callouts: &[NotebookCallout {
                style: CalloutStyle::PurpleDashed,
                title: "Multi-Branch A/B Experiments in One Binary",
                body: "Because each ONNX model artifact is compact and self-contained, a single service instance can load control and treatment ranker branches side by side at startup — routing each request by experiment flag with zero extra network hops and isolated pools per branch.",
                link: None,
            }],
            sticky_notes: &[
                StickyNote {
                    tone: StickyTone::Yellow,
                    title: "Graceful Feature Fallbacks",
                    items: &[
                        "Keep strict per-request timeouts on external feature stores",
                        "Fall back cleanly to neutral default values on missing features or timeouts",
                        "Preserve baseline retrieval ordering if the ranker is bypassed",
                    ],
                },
                StickyNote {
                    tone: StickyTone::Pink,
                    title: "Export & Parity Verification",
                    items: &[
                        "Replay real candidate feature sets through both Python and ONNX models",
                        "Verify floating-point score tolerance AND exact top-K rank order parity",
                        "Lock feature ordering with compile-time constants to prevent silent drift",
                    ],
                },
            ],
        },
        ArticleBlock::Heading("4. Proving Rank Parity Before Cutover"),
        ArticleBlock::Paragraph(
            "Exporting a tree ensemble to ONNX looks deceptive because the output is just floats — when something goes subtly wrong, nothing crashes. Common culprits include missing-value (`NaN`) default branch directions flipping during export, `float32` versus `float64` threshold rounding right on a split boundary, slight mismatches in categorical encoding, and unstable tie-breaking when two candidates land on identical scores.",
        ),
        ArticleBlock::Paragraph(
            "Checking aggregate offline NDCG alone rarely catches those single-query surprises because small regressions cancel out across averages. Before routing live traffic onto ONNX, we replayed representative query cohorts through both the legacy Python ranker and the Rust/ONNX path, asserting tight score tolerances and exact top-K rank-order agreement — deliberately including missing-feature and tied-score edge cases. Once parity held cleanly, loading control and treatment branches side by side inside the same binary let us roll out smoothly with zero extra service hops and immediate latency and CPU relief.",
        ),
    ],
    references: &[],
}];

pub const ROLES: &[Role] = &[
    Role {
        id: "bestbuy",
        company: "Best Buy",
        title: "Senior AI Engineer — AskBlue & Search 2.0",
        period: "May 2025 – Present",
        location: "Bengaluru, India",
        badge: Some("CURRENT"),
        current: true,
        story_kicker: "Full-Stack AI & Cost Impact",
        story_headline: "Bringing nine years of lessons together at scale",
        story_body: "Everything I've learned across analytics, finance, MLOps, and high-RPS search comes together here — turning engineering fundamentals into massive cost and speed wins. Moving GKE to ARM C4A (−30% latency), rewriting search & UI paths in Rust (Axum & Dioxus) to cut CPU by 95%, RAM by 98%, Search P50 latency by 50%, and agent cost per turn by ~14%, plus Cloud Trace observability (−20% pre-launch TTFT) and LLM-as-a-judge evals.",
        story_takeaway: "−95% CPU · −50% Search P50 · −14% agent cost / turn",
        bullets: &[
            "Migrated the Search 2.0 semantic search platform from Flask to FastAPI, then to Rust with Axum, consolidating microservices into a hexagonal monolith with bulkhead connection pools and concurrent recall fan-out. Cut CPU by 95%, RAM by 98%, Search P50 latency by 50%, drove ~$180K/yr (~$500/day) in savings, and reduced end-to-end agentic cost per turn by ~14%.",
            "Independently identified a 3-generation GKE migration from x86 n1-standard-16 to ARM c4a-standard-16 (Google Cloud Titanium) and partnered with the Platform team for adoption across AML, achieving an immediate 30% latency drop and 20% pod reduction; later right-sized node pools to c4a-highcpu-8, cutting idle per-node cost by 57%.",
            "Migrated Python-based LTR inference to ONNX Runtime, reducing inference latency 3× to predictable single-digit-millisecond scoring.",
            "Supported the setup of NER, sparse, and ESCI models in the search stack and managed ongoing model upgrades.",
            "Optimised holiday-season infrastructure costs by tuning Kubernetes HPA, adding requests-per-second (RPS) scaling, and right-sizing CPU and GPU deployments.",
            "Migrated agentic tracing off an inefficient Cloud Run Arize Phoenix collector to Google Cloud Trace + structured logs, diagnosing latency spikes to cut pre-launch TTFT by 20%, alongside Gemma vs. Gemini dashboards and Cloud Monitoring + GoAlert on-call routines.",
            "Resolved multi-second tail-latency spikes in the GPU-hosted ESCI model (~96% / 25× tail reduction) through asynchronous write-back caching and reduced logging overhead.",
            "Set up LLM-as-a-judge regression evaluation, an API comparator, endpoint smoke tests, and self-service performance testing — cutting product validation from 1–2 days to under 1 hour.",
            "Evolved a plain chat-only Chainlit / Streamlit UI into a unified Rust Dioxus suite under a single endpoint (Chat Comparator, Perf Testing, Regression Evals, and utilities), reducing UI compute costs by 27×.",
        ],
    },
    Role {
        id: "falabella",
        company: "Falabella",
        title: "Senior Machine Learning Engineer",
        period: "April 2023 – April 2025",
        location: "Bengaluru",
        badge: None,
        current: false,
        story_kicker: "Search & High-RPS Scale",
        story_headline: "Where systems engineering truly clicked",
        story_body: "Falabella is where I learned search inside out and picked up the real craft of scaling — handling high RPS, stress-testing up to 15,000 RPS for biannual cyber events, moving synchronous Flask APIs to async FastAPI (−40% timeouts), and rebuilding LTR retraining with Polars from 24 hours down to under 15 minutes.",
        story_takeaway: "Learned search, 15K RPS load readiness & 15-min LTR",
        bullets: &[
            "Migrated backend services from Flask to FastAPI using asynchronous programming, reducing daily timeouts by 40%. Added continuous monitoring for API and model-inference pipelines with Slack, Loki, and Datadog.",
            "Revamped the LTR model retraining process using Polars, reducing model creation time from 24 hours to under 15 minutes and cloud costs by over 20% across five business units while optimizing for NDCG, RPV, and CTR.",
            "Built a related-keywords search feature that increased user engagement by 7% across two major business segments.",
            "Improved code maintainability while reducing CPU and RAM consumption; migrated Pandas jobs to Polars to minimize job failures and integrated MLOps with Kubernetes CronJobs.",
            "Engineered a cookie-based A/B testing solution that eliminated reliance on third-party tools and saved $50k annually in software costs.",
            "Played a key role in the cyber team's performance testing up to 15,000 RPS, strengthening system resilience ahead of biannual cyber events.",
        ],
    },
    Role {
        id: "accenture",
        company: "Accenture AI",
        title: "Data Science Consultant",
        period: "December 2020 – April 2023",
        location: "Bengaluru",
        badge: None,
        current: false,
        story_kicker: "MLOps & Production Craft",
        story_headline: "Discovering engineering over pure science",
        story_body: "Accenture is where I really learned engineering. Working heavily on the MLOps side — automating GCP dev, stage, and prod environments with reusable Terraform workflows (−50% manual setup) — showed me that I enjoyed engineering even more than pure data science, because getting models reliably into production mattered so much.",
        story_takeaway: "Turning point: Productionizing ML > pure modeling",
        bullets: &[
            "Collaborated with clients in the CPG and banking sectors to craft tailored proposals using Google Cloud Platform solutions, contributing to securing contracts worth $2 million.",
            "Crafted a data-driven solution to streamline the decommissioning lifecycle of 3G telecommunications infrastructure, leading to the successful removal of over 150 towers in the London outskirts using Vertex AI.",
            "Constructed robust Terraform automation workflows for GCP resource management in dev, stage, and prod ecosystems, achieving a 50% reduction in manual setup efforts while enhancing consistency across ML projects.",
        ],
    },
    Role {
        id: "kaleidofin",
        company: "Kaleidofin",
        title: "Data Science Analyst",
        period: "June 2019 – December 2020",
        location: "Chennai",
        badge: Some("Employee #70 · Seed"),
        current: false,
        story_kicker: "Mutual Fund Risk Analytics",
        story_headline: "Safeguarding underbanked savers with data",
        story_body: "An opportunity opened up at seed-stage Kaleidofin to dive deeper into mutual fund analytics, and this place taught me how real risk analysis works. Scraping AMFI NAV data and building Sharpe Ratio & credit-quality tooling helped us keep underbanked customers out of Franklin MF months before its $3.4B collapse — work I'm genuinely proud of.",
        story_takeaway: "Proud moment: Avoided $3.4B Franklin MF collapse",
        bullets: &[
            "Designed a data analysis framework for consumer and corporate portfolios, reducing analysis time by 40%, enabling faster investment decisions and improving responsiveness to market changes.",
            "Scraped AMFI daily NAV feeds and built Sharpe Ratio & credit-quality risk tooling — flagging hidden credit risk behind Franklin MF's +1–2% XIRR ahead of its $3.4 billion collapse and safeguarding underbanked customers.",
        ],
    },
    Role {
        id: "fundsindia",
        company: "FundsIndia",
        title: "Data Analyst",
        period: "May 2018 – June 2019",
        location: "Bengaluru",
        badge: None,
        current: false,
        story_kicker: "Finance & Product Design",
        story_headline: "Entering finance through product analytics",
        story_body: "Following my pull toward finance brought me to FundsIndia, where I focused on product analytics and worked closely with the product and design teams. Mapping mutual fund conversion funnels (+15% conversion) and call-center drop-offs taught me how thoughtful financial products are designed around real users.",
        story_takeaway: "Worked closely with Product & Design · +15% conversion",
        bullets: &[
            "Analyzed call center data to improve operations, reducing incoming call drop-offs by 10% and increasing customer retention and satisfaction by 15%.",
            "Designed an interactive Product Analytics Dashboard to analyze conversion funnels for mutual fund products, identifying key bottlenecks and driving a 15% increase in conversion rates.",
        ],
    },
    Role {
        id: "musigma",
        company: "MuSigma",
        title: "Trainee Decision Scientist",
        period: "July 2017 – April 2018",
        location: "Bengaluru",
        badge: None,
        current: false,
        story_kicker: "Where It All Started",
        story_headline: "Learning the science of industry analytics",
        story_body: "This is where my career began — learning the science side of industry analytics from the ground up. I worked heavily on interactive pricing dashboards for Pfizer (~$1.2M/yr impact) and automated executive financial pipelines, while realizing my real interest lay in finance.",
        story_takeaway: "Started with dashboards & analytics → spark for finance",
        bullets: &[
            "Led the creation of interactive dashboards for Pfizer's patented drug division, enabling the sales team to analyze competitive pricing data and optimize insurance negotiations for an estimated $1.2 million in additional annual revenue.",
            "Developed a comprehensive data pipeline transforming raw financial data into polished daily presentations for the finance team, eliminating repetitive manual tasks.",
        ],
    },
];

pub const SKILL_GROUPS: &[SkillGroup] = &[
    SkillGroup {
        id: "search-ml",
        filter_label: "Search & ML",
        title: "Search & Machine Learning",
        items: &[
            ("Learning to Rank (LTR)", true),
            ("ONNX", true),
            ("ESCI", true),
            ("NER", false),
            ("XGBoost", false),
            ("Model Fine-Tuning", false),
            ("Ranking", false),
            ("Vertex AI", false),
            ("AWS AutoML", false),
        ],
    },
    SkillGroup {
        id: "ai-eval",
        filter_label: "Applied AI & Eval",
        title: "Applied AI & Evaluation",
        items: &[
            ("Gemini", true),
            ("LLM-as-a-Judge", true),
            ("Google ADK", true),
            ("Fine-tuned Gemma", false),
            ("A/B Testing", false),
            ("Performance Testing", false),
        ],
    },
    SkillGroup {
        id: "systems",
        filter_label: "Languages & Serving",
        title: "Languages & Serving",
        items: &[
            ("Rust", true),
            ("Python", true),
            ("Axum", true),
            ("FastAPI", true),
            ("Dioxus", true),
            ("Flask", false),
            ("Streamlit", false),
            ("Bash", false),
            ("LaTeX", false),
        ],
    },
    SkillGroup {
        id: "cloud",
        filter_label: "Cloud & MLOps",
        title: "Cloud & MLOps",
        items: &[
            ("Google Cloud (GCP)", true),
            ("Kubernetes (GKE)", true),
            ("Terraform", true),
            ("Helm", false),
            ("GitLab", false),
            ("K9s", false),
            ("Makefile", false),
            ("Pre-Commit", false),
        ],
    },
    SkillGroup {
        id: "observability",
        filter_label: "Observability",
        title: "Observability",
        items: &[
            ("Google Cloud Trace", true),
            ("Cloud Logging", true),
            ("Datadog", false),
            ("Loki", false),
        ],
    },
    SkillGroup {
        id: "data",
        filter_label: "Data & Analytics",
        title: "Data & Analytics",
        items: &[
            ("Polars", true),
            ("BigQuery", true),
            ("Pandas", false),
            ("NumPy", false),
            ("MongoDB", false),
            ("Data Studio", false),
        ],
    },
];

pub const EDUCATION: &[Education] = &[
    Education {
        kind: "Graduate Degree",
        school: "Georgia Institute of Technology",
        degree: "MS, Analytics — Computational Track",
        location: "Atlanta, US",
        url: Some((
            "Parchment verified diploma",
            "https://www.parchment.com/lp/award/ed53759e-129b-4fdc-a78d-e90fa10e8197",
        )),
    },
    Education {
        kind: "Undergraduate Degree",
        school: "BMS Institute of Technology",
        degree: "B.E., Electronics & Communication",
        location: "Bengaluru, India",
        url: None,
    },
];

pub const CERTIFICATIONS: &[Certification] = &[
    Certification {
        issuer: "Google Cloud · Verified",
        title: "GCP Professional Data Engineer",
        subtitle: "Credential.net verification",
        url: "https://www.credential.net/5a158b5b-5b95-4e79-868a-2cf6a4959512?key=c4a40ba808cb312664a87fb1f5ae292c984bcd3eafd3db40d07c5427e4b3752f",
    },
    Certification {
        issuer: "DeepLearning.AI · Coursera",
        title: "Deep Learning Specialization",
        subtitle: "Verified accomplishment",
        url: "https://www.coursera.org/account/accomplishments/specialization/GLDSULWYE2H4",
    },
    Certification {
        issuer: "Stanford Online · Coursera",
        title: "Machine Learning",
        subtitle: "Verified accomplishment",
        url: "https://www.coursera.org/account/accomplishments/verify/4P6GMFBUTRSD",
    },
];
