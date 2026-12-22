# AGENTS.md — Repository Guide & Engineering Notes

This file captures the architecture, design conventions, local toolchain workarounds, and Git/deployment workflow for **Aaron Joseph Mathew's** personal repository (`aaronjoseph/aaronjoseph`).

---

## 1. Repository Purpose

This repository serves two roles:
1. **GitHub Profile README** (`README.md`) — displayed on `https://github.com/aaronjoseph`.
2. **Personal Website & Interactive Résumé** — a **Rust + Dioxus 0.7 (WebAssembly)** static web application deployed via GitHub Pages.

---

## 2. Project Architecture

```text
.
├── Cargo.toml                       # Dioxus 0.7 ("web" feature), release profile tuned for WASM size
├── Dioxus.toml                      # App title, watcher paths, web.resource + web.resource.dev
├── index.html                       # Custom HTML shell with instant warm-paper "AJM" monogram splash loader
├── README.md                        # GitHub Profile README + quick start
├── AGENTS.md                        # This guide
├── .github/workflows/deploy.yml     # CI build (dx build --release) & GitHub Pages deployment
├── assets/
│   ├── favicon.svg                  # Custom geometric "AJM" monogram icon
│   └── main.css                     # Full warm editorial light-only design system + @media print résumé CSS
└── src/
    ├── main.rs                      # App shell, Portfolio/Blog/Résumé view switch, Cmd+K, Toast
    ├── data.rs                      # Single source of truth for all resume, telemetry, deep-dives, blog, career & cert data
    └── components/
        ├── mod.rs
        ├── navbar.rs                # Sticky warm editorial navbar, Cmd+K button, mobile drawer
        ├── hero.rs                  # Warm editorial intro (evanyou/eugeneyan style) + Search System / Agentic AI telemetry card
        ├── systems.rs               # Unified Architecture & Outcomes list (Best Buy → Falabella → Accenture AI) + slide-over Deep-Dive Drawer
        ├── journey.rs               # Narrative + interactive expandable 6-role Career Timeline
        ├── stack.rs                 # Filterable Technical Stack Matrix
        ├── blog.rs                  # Standalone Blog page (left-timestamp Timeline + By-Topic Tree + serif Article Reader) + homepage Latest Writing strip
        ├── credentials.rs           # Education (Georgia Tech MS, BMSIT) + Verified Certification links
        ├── contact.rs               # Warm "Say hello" CTA card, one-click copy email, social links, Footer
        ├── resume.rs                # Dual-mode Résumé view: Styled + Plain/ATS-Compliant (with compact toggle & window.print())
        └── cmd_palette.rs           # Interactive Cmd/Ctrl+K quick-jump, project inspector & action palette
```

### Content & Maintenance Guidelines
- **Edit data in one place:** Update `src/data.rs` for new roles, metrics, skills, or certifications — both the main portfolio and the Printable Résumé view read from `src/data.rs`.
- **Keep facts grounded:** Never invent GitHub repositories, fabricated metrics, or unverified links. All content reflects Aaron's real work history, benchmarks, and verified credentials.
- **Keep `README.md` in sync:** When major career milestones change in `src/data.rs`, reflect them in `README.md` as well.

### Blog Writing Style & Visuals
- **Write with depth, context, and narrative flow:** Blog essays should NOT read like terse resume bullets or overly compressed summaries. Take the space to explain the *problem*, *why naive approaches break*, *mental models*, *concrete trade-offs*, *failure modes*, and *how the pieces fit together step by step* in a warm, thoughtful, first-person engineering voice.
- **Use grounded concrete examples:** Walk readers through realistic request paths, code snippets (`rust`, `toml`, `shellsession`), and before/after comparisons so someone unfamiliar with the system genuinely learns the pattern — without leaking confidential employer data.
- **Strict confidentiality boundary:** Never include Best Buy, AskBlue, AML, internal IPs/env names/buckets/keys, or exact internal P50/P95/TTFT/cost-per-turn dollar/cent figures inside blog posts. Discuss architectural patterns, reasoning, and relative improvements only.
- **Add live animated SVG visuals where motion clarifies the concept:** Prefer handcrafted PlanetScale-style inline SVG + `requestAnimationFrame` + `getPointAtLength()` diagrams (with `IntersectionObserver` pause-offscreen, `prefers-reduced-motion` guard, and a **Pause / Play** button) for architecture flows, concurrency pools, caching lanes, and request/memory races. Keep purely language/type-system posts clean without forcing animations where they don't add intuition.
- **Visual layout consistency:** Both the Blog landing index and the central article lane share a wide `980px` reading column, with Left (`Recent Posts`) and Right (`Reading Guide`) rails pushed outward on wide viewports for generous breathing room and seamless index-to-article transitions.
- **Notebook & Interactive Lab Default Surface (`.nb-sheet` / `.nb-yellow-pad`):** Always use the consistent **Warm Cream Ruled Notebook Paper** style (`background-color: #faf7ef`, subtle slate-blue horizontal rules `rgba(130, 155, 168, 0.16)`, coral vertical margin rule `rgba(240, 139, 109, 0.36)`, `1px solid rgba(44, 42, 53, 0.12)` border, `18px` radius, `var(--shadow-sm)`) across interactive labs, architecture notebooks, and roadmap/checklist cards. Every notebook paper card should open with a consistent bold **Patrick Hand** charcoal-black heading (`.emb-cmp-lead` / `.nb-yellow-lead`, `#25221d`) explaining what the card covers. For handwritten roadmap cards (`ArticleBlock::NotebookChecklist`), lock **Patrick Hand** to a `32px` baseline rule grid (`background-position: 0 0, 0 13px`) so every line sits cleanly right above its rule, with terracotta inline-code tokens (`#a84225`) and eucalyptus sage footer notes (`#2b6350`).

---

## 3. Design System

- **Aesthetic:** *Soothing Warm Oat, Eucalyptus Sage & Terracotta Clay* — friendly, low-glare surfaces with playful tactile spring micro-interactions and zero harsh `#ffffff` screen brightness:
  1. **Base Layer:** Soft Warm Oat Linen (`#f2eee6`) with gentle muted sage, dusty peach, and lavender canvas swooshes
  2. **Pastel Band Layer:** Warm Pebble (`#e7e0d3`), Dusty Blush (`#e8cdc2` / `#f3e7e1`), Eucalyptus Sage Mist (`#e1ede7`), and Soft Chamomile (`#f2e8cd`)
  3. **Elevated Layer:** Soft Warm Ivory (`#faf8f3`) floating cards with generous `22px–30px` radii and springy hover lifts
- **Theme:** Light-only, low-glare warm palette (no dark mode toggle).
- **Palette:**
  - Base Oat Linen: `#f2eee6` · Warm Pebble: `#e7e0d3` · Floating Warm Ivory: `#faf8f3`
  - Dusty Blush: `#e8cdc2` · Warm Terracotta Peach CTA: `#d97c60` · Misty Lavender: `#7b7296`
  - Eucalyptus Sage: `#3f7c66` · Warm Slate Charcoal Ink: `#32323d`
- **Typography:** `Plus Jakarta Sans` (friendly rounded-geometric headings), `Nunito Sans` (soft, zero-fatigue humanist portfolio copy), `Inter` (clean technical reading font for blog prose), `Patrick Hand` (handwritten notebook roadmap cards), `Lora` (gentle serif for captions & accents), `JetBrains Mono` (friendly rounded monospace for timestamps, metrics, code, chips).
- **Mobile Polish:** Full-width spacious buttons on mobile (`min-height: 46px`), horizontal swipeable filter pills, full-width segmented mode switches, and an uncrowded mobile navbar.
- **Print Support:** `assets/main.css` includes `@media print` rules so clicking **Print / Save PDF** in the Résumé view strips the navbar/toolbar and renders a clean white ATS-friendly or styled document.

---

## 4. Build, Dev & Corporate Laptop Toolchain Notes

### Standard Commands
```bash
# Local dev server with hot reload
dx serve --platform web

# Type-check WASM target
cargo check --target wasm32-unknown-unknown

# Production release WebAssembly build
dx build --platform web --release
# Output: target/dx/aaronjoseph/release/web/public/
```

### Known Local Environment Details
1. **Dioxus CLI (`dx 0.7.x`) & `Dioxus.toml`:**
   - Dioxus 0.7 requires `[web.resource.dev]` alongside `[web.resource]`.
2. **Release profile (`Cargo.toml`) — do not set `strip = true`:**
   - Setting `strip = true` triggers `rust-objcopy` during `dx build --release`, which can fail on macOS Apple Silicon toolchains with `dyld: Library not loaded: @rpath/libLLVM.dylib`. Keeping `opt-level = "z"`, `lto = true`, and `codegen-units = 1` (without `strip = true`) avoids this error while keeping the WASM bundle compact.
3. **Corporate TLS Inspection (HTTPS `UnknownIssuer`):**
   - Tools that bundle their own root CA list instead of reading the macOS system trust store may fail with `UnknownIssuer` when downloading over HTTPS.
   - **Rust / Dioxus offline builds:** Once crates and `~/.dx/tools/` are cached, prefer:
     ```bash
     cargo check --target wasm32-unknown-unknown --offline
     CARGO_NET_OFFLINE=true dx build --platform web --release
     ```
   - **Node tools (if ever used):** Pass `NODE_USE_SYSTEM_CA=1` (Node `v25+`) so Node trusts the macOS system certificate store.

---

## 5. Repo-Local Personal Git & GitHub Auth Setup

Because this repository is worked on from a corporate laptop whose global Git config and macOS Keychain point to a work GitHub account (`Aaron-Mathew-A3126435_bestbuy`), **never modify global Git config**.

Instead, this repository's local `.git/config` overrides identity and credentials **for this repo only**:

```ini
[user]
	name = Aaron Joseph Mathew
	email = aaronjosephmathew@gmail.com
[credential]
	helper =
	helper = !/opt/homebrew/bin/gh auth git-credential
```

How this works:
- `[user]` is repo-local (`git config --local`), keeping global work commits untouched.
- The blank `helper =` resets Git's inherited global credential helper chain so Git does not send the corporate macOS Keychain token.
- `helper = !/opt/homebrew/bin/gh auth git-credential` delegates authentication to the GitHub CLI (`gh`), where the personal `aaronjoseph` account is logged in (`gh auth status`).
- For any standalone/temporary directory push (e.g., pushing a build directory that does not share `.git/config`), pass the credential helper flags inline:
  ```bash
  git -c credential.helper= \
      -c 'credential.helper=!/opt/homebrew/bin/gh auth git-credential' \
      push origin master
  ```

---

## 6. GitHub Pages Deployment

- Workflow: `.github/workflows/deploy.yml` (triggers on push to `master`/`main` or `workflow_dispatch`).
- Automatically detects the repository name:
  - If deployed from `aaronjoseph/aaronjoseph.github.io`, builds with root base path (`/`).
  - If deployed from `aaronjoseph/aaronjoseph`, builds with `--base-path aaronjoseph` (published at `https://aaronjoseph.github.io/aaronjoseph/`).
- Adds `.nojekyll` and copies `index.html` to `404.html` before uploading `target/dx/aaronjoseph/release/web/public` to GitHub Pages.
- **One-time repo setting:** In GitHub → **Settings → Pages**, set **Source** to **GitHub Actions**.
