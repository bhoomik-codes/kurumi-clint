# KURUMI-SLINT — Implementation Plan
## Complete Port: Electron + React → Slint + Rust

> **Repo name**: `kurumi-slint`
> **Source**: KURUMI Electron v1.0.0 (all phases 1–10 complete)
> **Target**: Native desktop app — Slint UI + Rust backend
> **Aesthetic**: Full "Cursed Blood" theme parity — glassmorphism, blood reds, particle FX
> **Platforms**: Windows 11, macOS 13+, Linux (Ubuntu 22+)

---

## Table of Contents

1. [Technology Stack Mapping](#1-technology-stack-mapping)
2. [Architecture Overview](#2-architecture-overview)
3. [Directory Layout](#3-directory-layout)
4. [Technology Decisions & Rationale](#4-technology-decisions--rationale)
5. [Visual Design System in Slint](#5-visual-design-system-in-slint)
6. [Phase-by-Phase Implementation](#6-phase-by-phase-implementation)
7. [Feature-by-Feature Mapping](#7-feature-by-feature-mapping)
8. [IPC → Rust Backend Mapping](#8-ipc--rust-backend-mapping)
9. [Database Schema (unchanged)](#9-database-schema)
10. [Dependency List](#10-dependency-list)
11. [Build & Packaging](#11-build--packaging)
12. [Risk Register & Mitigation](#12-risk-register--mitigation)
13. [Development Milestones](#13-development-milestones)

---

## 1. Technology Stack Mapping

### Full Electron → Slint Equivalents

| Electron/React Layer | Slint/Rust Equivalent | Notes |
|---|---|---|
| Electron 30 (shell) | Native OS process via `cargo run` / `slint` crate | No Chromium overhead |
| React 18 + TSX | Slint `.slint` UI files | Declarative, reactive, compiled |
| Vite 5 + HMR | `cargo watch` + Slint live-reload | Similar DX |
| Tailwind CSS | Slint properties + custom design tokens | Defined in `.slint` globally |
| Zustand 4 | Rust `Arc<Mutex<AppState>>` + Slint model bindings | Thread-safe shared state |
| React Router v6 | Slint `StackLayout` / page switch via `current-page` property | Single-window navigation |
| Electron `contextBridge` / IPC | Slint `invoke_from_event_loop` + Rust callbacks | Direct fn calls, no serialization |
| `better-sqlite3` | `rusqlite` crate | Same SQLite, FTS5 retained |
| `electron-store` | `serde_json` + config file via `dirs` crate | OS config dir |
| `ollama` npm pkg | `reqwest` HTTP client (async) calling Ollama REST | Same API endpoints |
| `@xenova/transformers` (ONNX) | `ort` crate (ONNX Runtime Rust bindings) | Same ONNX models |
| LanceDB JS | `lancedb` Rust crate (official) | Same embedded vector DB |
| `pdf-parse` / `pdfjs-dist` | `pdf-extract` or `lopdf` crate | Text extraction |
| `mammoth` (DOCX) | `docx-rs` crate (read mode) | DOCX text extraction |
| `xlsx` (SheetJS) | `calamine` crate | XLSX/XLS/CSV reading |
| Framer Motion 11 | Slint built-in `animate` + `PropertyAnimation` | Native GPU animations |
| `lucide-react` | Slint SVG `Image` elements or embedded icon font | SVG icons in `.slint` |
| `sonner` (toasts) | Custom Slint `ToastPopup` component | Overlay toast in Slint |
| `@radix-ui/*` | Custom Slint `Dialog`, `Popup`, `ComboBox` | Native equivalents |
| `@dnd-kit/core` | Slint drag-enabled elements (experimental) | Manual pointer tracking |
| `react-markdown` | `pulldown-cmark` → Slint rich-text renderer | Markdown to Slint widgets |
| `shiki` / highlight.js | `syntect` crate → colored text segments | Syntax highlighting |
| `mermaid` | WebView component for Mermaid (HTML fallback) | See §7.5 |
| `@babel/standalone` | WebView iframe sandbox | React artifacts via WebView |
| `KaTeX` | WebView (KaTeX bundle) | Math rendering |
| `recharts` / `d3` | `plotters` crate or WebView fallback | Charts |
| `whisper.cpp` / ONNX Whisper | `whisper-rs` Rust bindings | STT in worker thread |
| Web Speech API (TTS) | OS TTS via `tts` crate | Cross-platform native TTS |
| `nvidia-smi` / system APIs | `nvml-wrapper` or `sysinfo` crate | GPU/RAM stats |
| NVIDIA NIM API | `reqwest` HTTP client | Same REST endpoints |
| Electron auto-updater | `self_update` crate | Cross-platform update |

---

## 2. Architecture Overview

```
kurumi-slint/
│
├── UI Layer (Slint)
│   ├── .slint files → compiled to Rust at build time
│   ├── All layout, theming, animations defined here
│   └── Bindings expose Rust data → Slint properties/models
│
├── App Layer (Rust main thread)
│   ├── Slint event loop (single thread requirement)
│   ├── Callback registration (button clicks, input changes)
│   └── Dispatches to async runtime for all I/O
│
├── Async Runtime (Tokio)
│   ├── Ollama HTTP streaming
│   ├── Image generation HTTP calls
│   ├── NVIDIA NIM API calls
│   └── File I/O, database queries
│
├── Worker Threads
│   ├── ONNX Embedding worker (nomic-embed-text)
│   ├── Whisper STT worker
│   └── LanceDB vector operations
│
└── Persistence
    ├── rusqlite (SQLite + FTS5) — chat history
    ├── lancedb — vector store
    └── serde_json config file — app settings
```

### Key Architectural Difference from Electron

In Electron, the renderer (browser) and main process communicated via IPC serialization. In Slint/Rust:

- **No serialization overhead** — Rust callbacks are called directly from the Slint event loop
- **Single process** — no multi-process sandboxing; security is handled at the OS level
- **Thread safety** — Slint UI runs on main thread; async I/O via Tokio; worker threads for heavy CPU tasks; `invoke_from_event_loop` bridges them back to UI
- **Artifact sandboxing** — WebView component used for HTML/React artifacts (same iframe semantics)

---

## 3. Directory Layout

```
kurumi-slint/
├── Cargo.toml                    # Workspace root
├── Cargo.lock
├── build.rs                      # Slint compile step
├── .github/
│   └── workflows/
│       └── ci.yml                # Rust CI (fmt, clippy, test, build)
│
├── ui/                           # All Slint UI files
│   ├── globals.slint             # CSS variables equivalent: colors, typography
│   ├── animations.slint          # Reusable PropertyAnimation definitions
│   ├── app.slint                 # Root window + page router
│   │
│   ├── components/
│   │   ├── layout/
│   │   │   ├── sidebar.slint
│   │   │   ├── topbar.slint
│   │   │   ├── statusbar.slint
│   │   │   └── particle_background.slint
│   │   │
│   │   ├── chat/
│   │   │   ├── chat_window.slint
│   │   │   ├── message_bubble.slint
│   │   │   ├── input_area.slint
│   │   │   ├── attachment_chip.slint
│   │   │   └── streaming_indicator.slint
│   │   │
│   │   ├── artifacts/
│   │   │   ├── artifact_container.slint  # Routes to correct artifact type
│   │   │   ├── code_artifact.slint       # Syntax-highlighted code block
│   │   │   ├── webview_artifact.slint    # React/HTML/Mermaid/Math sandbox
│   │   │   ├── chart_artifact.slint      # Plotters-based chart
│   │   │   └── image_artifact.slint
│   │   │
│   │   ├── models/
│   │   │   ├── model_switcher.slint
│   │   │   ├── model_card.slint
│   │   │   ├── model_downloader.slint
│   │   │   └── model_parameters.slint
│   │   │
│   │   ├── documents/
│   │   │   ├── document_uploader.slint
│   │   │   ├── rag_panel.slint
│   │   │   └── chunk_viewer.slint
│   │   │
│   │   ├── imagegen/
│   │   │   ├── imagegen_panel.slint
│   │   │   ├── imagegen_settings.slint
│   │   │   ├── gallery.slint
│   │   │   └── img2img_panel.slint
│   │   │
│   │   └── ui/                   # Primitive design-system components
│   │       ├── glass_panel.slint
│   │       ├── cursed_button.slint
│   │       ├── cursed_input.slint
│   │       ├── cursed_slider.slint
│   │       ├── cursed_select.slint
│   │       ├── cursed_badge.slint
│   │       ├── cursed_progress.slint
│   │       ├── section_header.slint
│   │       ├── spinner.slint
│   │       └── toast_popup.slint
│   │
│   └── pages/
│       ├── chat_page.slint
│       ├── models_page.slint
│       ├── model_store_page.slint
│       ├── documents_page.slint
│       ├── imagegen_page.slint
│       ├── settings_page.slint
│       └── system_info_page.slint
│
├── src/                          # Rust source
│   ├── main.rs                   # Entry point: init Slint, start Tokio, register callbacks
│   ├── app_state.rs              # Arc<Mutex<AppState>> — global shared state
│   │
│   ├── services/
│   │   ├── mod.rs
│   │   ├── ollama.rs             # Ollama HTTP client (streaming via reqwest)
│   │   ├── database.rs           # rusqlite: schema, CRUD, FTS5
│   │   ├── embedding.rs          # ONNX Runtime embeddings worker
│   │   ├── vector_store.rs       # LanceDB interface
│   │   ├── parse.rs              # PDF/DOCX/XLSX/CSV/TXT parser
│   │   ├── image_gen.rs          # A1111 + ComfyUI REST bridge
│   │   ├── nvidia_nim.rs         # NVIDIA NIM cloud API client
│   │   ├── stt.rs                # Whisper ONNX STT worker
│   │   ├── tts.rs                # OS TTS via `tts` crate
│   │   └── system_info.rs        # GPU/RAM/CPU stats
│   │
│   ├── ipc/                      # Callback handlers (replaces Electron IPC)
│   │   ├── mod.rs
│   │   ├── chat.rs               # Chat callbacks: send, abort, export
│   │   ├── models.rs             # Model list, pull, delete, switch
│   │   ├── store.rs              # HuggingFace + Ollama library search
│   │   ├── rag.rs                # Index doc, search, delete
│   │   ├── imagegen.rs           # txt2img, img2img, save
│   │   ├── settings.rs           # Read/write app config
│   │   └── window.rs             # Minimize, maximize, close
│   │
│   ├── models/                   # Data models (serde)
│   │   ├── mod.rs
│   │   ├── conversation.rs
│   │   ├── message.rs
│   │   ├── ollama_model.rs
│   │   ├── document.rs
│   │   ├── image_gen.rs
│   │   └── settings.rs
│   │
│   └── utils/
│       ├── mod.rs
│       ├── markdown.rs           # pulldown-cmark → Slint rich text
│       ├── syntax.rs             # syntect → colored text spans
│       ├── artifact_parser.rs    # Detect artifact type from code fence
│       ├── token_counter.rs      # Rough token estimation
│       └── file_utils.rs
│
├── assets/
│   ├── icon.png                  # 1024×1024 KURUMI logo
│   ├── icon.ico
│   ├── icon.icns
│   ├── splash.png
│   ├── fonts/
│   │   ├── Cinzel-Regular.ttf
│   │   ├── Cinzel-Bold.ttf
│   │   ├── CinzelDecorative-Regular.ttf
│   │   ├── JetBrainsMono-Regular.ttf
│   │   └── Nunito-Regular.ttf
│   └── icons/                    # SVG icons (lucide equivalents)
│       └── *.svg
│
└── tests/
    ├── ollama_payload_test.rs
    ├── imagegen_payload_test.rs
    ├── rag_pipeline_test.rs
    └── markdown_render_test.rs
```

---

## 4. Technology Decisions & Rationale

### 4.1 Why Slint?

| Criteria | Slint |
|---|---|
| **Native rendering** | GPU-accelerated via FemtoVG / Skia / Qt backend |
| **Declarative UI** | `.slint` files with live-preview tool |
| **Rust-first** | Zero-cost bindings, no serialization boundary |
| **Cross-platform** | Windows / macOS / Linux from one codebase |
| **Animations** | Built-in `PropertyAnimation`, `Easing` curves |
| **Custom styling** | Full color, border, shadow, blur control |
| **No browser runtime** | Ships as a single native binary |

### 4.2 Slint Limitations & Solutions

| Limitation | Solution |
|---|---|
| No CSS `backdrop-filter: blur` natively | Use `Rectangle` with a blurred background image layer technique, or ship frosted-glass shader via Slint's custom shader support (`slint::Image`) |
| No `<iframe>` for artifact sandboxing | Use `slint::platform::software_renderer` + embedded WebView crate (`wry`) for HTML/React/Mermaid/Math artifacts |
| No particle canvas | Custom Slint animation loop or a background WebView with particle canvas |
| Markdown rendering | `pulldown-cmark` converts Markdown to a series of Slint `Text` / `Rectangle` elements rendered in a custom `MarkdownView` component |
| Mermaid diagrams | Rendered via embedded WebView with Mermaid JS bundle |
| KaTeX math | Rendered via embedded WebView with KaTeX bundle |
| React live artifacts | Rendered via embedded WebView (Babel + React in srcdoc) |

### 4.3 WebView Strategy (`wry`)

`wry` (the same WebView library used by Tauri) provides OS-native WebView:
- Windows: WebView2 (Chromium-based)
- macOS: WKWebView
- Linux: WebKitGTK

Used **only** for:
1. React artifact sandbox
2. HTML artifact sandbox
3. Mermaid diagram rendering
4. KaTeX math rendering
5. Particle background canvas (optional — can also be pure Slint)

All other UI is pure native Slint — no WebView overhead for chat, models, settings, etc.

### 4.4 Async Architecture

```
main thread (Slint event loop)
    │
    ├── registers callbacks → Rust closures
    │
    └── callback fired by user input
            │
            └── tokio::spawn(async move { ... })
                    │
                    ├── await HTTP / DB / File I/O
                    │
                    └── slint::invoke_from_event_loop(|| {
                            // update UI model properties
                        })
```

This mirrors the Electron main-process / renderer-process pattern with cleaner ergonomics.

---

## 5. Visual Design System in Slint

### 5.1 Global Color Tokens (`ui/globals.slint`)

```slint
export global CursedTheme {
    // Core Blacks
    out property <color> bg-void:        #050305;
    out property <color> bg-abyss:       #0A0508;
    out property <color> bg-dark:        #110810;
    out property <color> bg-glass:       rgba(18, 6, 14, 0.72);
    out property <color> bg-glass-hover: rgba(28, 10, 22, 0.85);

    // Blood Reds
    out property <color> red-core:       #8B0000;
    out property <color> red-bright:     #C41E3A;
    out property <color> red-glow:       #FF2244;
    out property <color> red-muted:      #5C1A2A;
    out property <color> red-vein:       #991B1B;

    // Purples
    out property <color> purple-deep:    #1A0A2E;
    out property <color> purple-mid:     #4B0082;
    out property <color> purple-glow:    #7B2FBE;

    // Text
    out property <color> text-primary:   #F5E6E8;
    out property <color> text-secondary: #B09098;
    out property <color> text-dim:       #6B4A52;
    out property <color> text-accent:    #FF6B7A;

    // Borders
    out property <color> border-vein:    rgba(139, 0, 0, 0.4);
    out property <color> border-glass:   rgba(196, 30, 58, 0.2);

    // Typography
    out property <string> font-display:  "Cinzel";
    out property <string> font-mono:     "JetBrains Mono";
    out property <string> font-body:     "Nunito";
    out property <string> font-accent:   "Cinzel Decorative";

    out property <length>  font-size-sm:  12px;
    out property <length>  font-size-base: 14px;
    out property <length>  font-size-lg:  16px;
    out property <length>  font-size-xl:  20px;
    out property <length>  font-size-2xl: 28px;

    // Radius
    out property <length> radius-sm:   4px;
    out property <length> radius-md:   8px;
    out property <length> radius-lg:  12px;
    out property <length> radius-xl:  16px;
}
```

### 5.2 Glass Panel Component (`ui/components/ui/glass_panel.slint`)

```slint
// Reusable glassmorphism container — equivalent to GlassPanel.tsx
export component GlassPanel inherits Rectangle {
    in property <bool> hovered: false;

    background: hovered ? CursedTheme.bg-glass-hover : CursedTheme.bg-glass;
    border-color: CursedTheme.border-glass;
    border-width: 1px;
    border-radius: CursedTheme.radius-lg;

    // Inner highlight (top edge shimmer)
    Rectangle {
        height: 1px;
        background: rgba(255, 255, 255, 0.05);
        y: 0;
    }

    // Glow drop-shadow approximated via border + background
    drop-shadow-color: rgba(255, 34, 68, 0.15);
    drop-shadow-blur: 20px;
    drop-shadow-offset-y: 4px;
}
```

### 5.3 Animations (`ui/animations.slint`)

```slint
export global Animations {
    // Glow pulse for active elements
    out property <duration> glow-pulse-duration: 2000ms;
    out property <easing>   glow-ease: ease-in-out;

    // Slide-in transitions
    out property <duration> slide-duration: 250ms;
    out property <easing>   slide-ease: ease-out;

    // Streaming cursor blink
    out property <duration> cursor-blink: 600ms;
}
```

### 5.4 Particle Background

Implemented as a `Canvas` element in Slint using the `slint::graphics::Path` API, or as a WebView with a tiny canvas particle script. 30–40 crimson/red particles float slowly — replicated from the Electron `ParticleBackground.tsx` canvas logic.

---

## 6. Phase-by-Phase Implementation

### Phase 1 — Project Scaffold & Core Shell (Week 1)

**Goal:** App opens with the Cursed Blood theme, frameless window, and correct layout regions.

**Tasks:**
1. `cargo new kurumi-slint --bin` + set up `Cargo.toml` with Slint + Tokio dependencies
2. `build.rs` — compile all `.slint` files via `slint_build`
3. `ui/globals.slint` — full `CursedTheme` global with all color/font tokens
4. `ui/app.slint` — root `Window` with custom title bar (no OS frame), particle background, and `StackLayout` for page routing
5. `ui/components/layout/sidebar.slint` — left nav structure (no data yet)
6. `ui/components/layout/topbar.slint` — model switcher placeholder, window controls (minimize/maximize/close)
7. `ui/components/layout/statusbar.slint` — bottom bar structure
8. `src/main.rs` — init Slint window, register window control callbacks (minimize/maximize/close)
9. Custom fonts loaded via `slint::platform::set_platform` or `ui/globals.slint` `@import font`
10. Basic particle canvas background (Canvas element with animation timer)

**Deliverable:** Empty app shell, correct theme, frameless window with working title bar controls.

---

### Phase 2 — Database & Ollama Core (Week 2)

**Goal:** Chat works end-to-end with SQLite persistence.

**Tasks:**
1. `src/services/database.rs` — full `rusqlite` schema (conversations, messages, model_metadata, prompt_library, personas FTS5 virtual table); matches the exact SQLite schema from the Electron version
2. `src/services/ollama.rs` — `reqwest`-based async Ollama client:
   - `list_models()` → `GET /api/tags`
   - `chat_stream()` → `POST /api/chat` with `stream: true`, returns `impl Stream<Item=ChatChunk>`
   - `pull_model()` → `POST /api/pull` with streaming progress
   - `delete_model()` → `DELETE /api/delete`
   - `show_model()` → `POST /api/show`
   - `check_status()` → `GET /` ping
3. `src/ipc/chat.rs` — send message callback: spawn Tokio task, stream chunks back via `invoke_from_event_loop`, save to DB
4. `ui/pages/chat_page.slint` — basic chat UI: message list, input area, send button
5. `ui/components/chat/message_bubble.slint` — user (right-aligned, red vein border) + assistant (left-aligned, purple tint) bubbles
6. `ui/components/chat/input_area.slint` — multiline text input (auto-grow), send button, token counter
7. `ui/components/chat/streaming_indicator.slint` — pulsing cursor `▊`, "Summoning from the void..." state
8. Streaming IPC pattern: `invoke_from_event_loop` updates a `VecModel<MessageData>` bound to the chat list
9. `src/ipc/models.rs` — list models, set active model; bind to TopBar model switcher
10. Ollama startup check: on launch, ping `localhost:11434`; if down, show setup screen

**Deliverable:** Working streaming chat with SQLite persistence. Model switcher functional.

---

### Phase 3 — Full Chat UI Polish (Week 3)

**Goal:** Complete feature-parity chat experience.

**Tasks:**
1. **Conversation sidebar** (`ui/components/layout/sidebar.slint`):
   - `VecModel<ConversationData>` bound list of conversations
   - Click to load, delete (with confirmation dialog), pin/unpin
   - "New Chat" button
   - Search input with FTS5 query → `src/services/database.rs search_conversations()`
2. **Message bubble enhancements:**
   - Model name badge, timestamp, token count (hover reveal via `TouchArea`)
   - Copy button, regenerate button, edit button (hover state via `HoverArea`)
3. **Markdown rendering** (`src/utils/markdown.rs`):
   - `pulldown-cmark` parses Markdown
   - Output: `MarkdownSegment` enum (Paragraph, Heading, CodeBlock, InlineCode, Bold, Table, etc.)
   - `ui/components/chat/markdown_view.slint` — renders segments as Slint native elements
   - Syntax highlighting for code blocks via `syntect` → colored text spans
4. **Auto-scroll** — Slint `ListView` with `set_current_item` to scroll to bottom on new message
5. **Conversation management:**
   - Auto-title generation (first message → `ollama:generate` short summary)
   - Export to Markdown / JSON (file dialog via `rfd` crate)
   - Branch from message (fork conversation in DB)
6. **Abort streaming** — cancel button during generation; drop the `reqwest` stream
7. **System prompt** — per-conversation textarea in a collapsible panel
8. **Multi-turn context** — full history sent to Ollama on each message

**Deliverable:** Full chat feature parity with Electron v0.5.0.

---

### Phase 4 — Model Management & Store (Week 4)

**Goal:** Models page and Model Store with full parity.

**Tasks:**
1. `ui/pages/models_page.slint` — grid of `ModelCard` components
2. `ui/components/models/model_card.slint`:
   - Name, family, size (GB), context window
   - Capability tags (vision / code / multilingual / fast) as `CursedBadge` components
   - Active indicator (glowing red border via animation)
   - Delete button + confirmation `Dialog`
3. `ui/components/models/model_downloader.slint` — pull model UI:
   - Progress bar per layer, streaming from `ollama.rs pull_model()`
   - Cancel pull support
   - Toast on completion/error
4. `ui/components/models/model_parameters.slint` — sliders for temperature, top_p, top_k, repeat penalty, context window; system prompt editor; save as preset
5. **Image checkpoints panel** — `imagegen:sd-models` equivalent: `GET /sdapi/v1/sd-models` → list in a separate panel on Models page
6. `ui/pages/model_store_page.slint` — dual-source browser:
   - Tabs: Ollama Library | HuggingFace GGUF
   - Search scope toggle: All / Language·Chat / Image·Diffusion
   - Debounced search input
7. `src/services/ollama.rs` — `scrape_ollama_library()`: HTTP fetch + HTML parse with `scraper` crate
8. `src/services/store.rs` — `search_huggingface()`: HuggingFace Hub API (`https://huggingface.co/api/models?filter=gguf&search=...`)
   - Sort by downloads / likes / newest
   - Quantization picker modal: list all `.gguf` files per repo with sizes
   - Direct pull via `hf.co/org/repo:Q4_K_M`
9. Installed detection — cross-reference HF/Ollama results with local model list → green "Installed" badge
10. Pagination controls

**Deliverable:** Full model management + Model Store parity with Electron v0.4.0 + v0.3.x.

---

### Phase 5 — Document Intelligence / RAG (Week 5)

**Goal:** Full RAG pipeline with knowledge base management.

**Tasks:**
1. `src/services/parse.rs` — file parsers:
   - PDF: `lopdf` or `pdf-extract` crate
   - DOCX: `docx-rs` read-only
   - XLSX/XLS: `calamine` crate
   - CSV: `csv` crate
   - TXT/MD: direct read
   - Images: send to Ollama vision model for description
2. Chunking logic: ~512 token segments with overlap (port from `ParseService.ts`)
3. `src/services/embedding.rs` — ONNX Runtime embeddings worker:
   - Load `nomic-embed-text` or `all-MiniLM` ONNX model via `ort` crate
   - Runs in a dedicated thread to avoid blocking Slint event loop
   - One-time download prompt UI in Settings if model not present
4. `src/services/vector_store.rs` — LanceDB via `lancedb` Rust crate:
   - `index_document()` — store chunks with metadata (filename, page, chunk_index)
   - `search()` — cosine similarity, top-K with min-score filter
   - `delete_document()` — remove all chunks for a document
   - `list_documents()` — distinct document metadata
5. `src/ipc/rag.rs` — callbacks: index, search, delete, list
6. `ui/pages/documents_page.slint` — knowledge base page:
   - Document list with status badges (indexed / pending / error)
   - Per-doc: name, size, chunk count, date
   - Delete button, "Ask this document" (create focused chat)
   - Drag-and-drop upload zone (`DropArea` + `TouchArea`)
7. `ui/components/chat/rag_panel.slint` — collapsible right panel in chat:
   - RAG toggle per message
   - Retrieved chunks display with source attribution (filename + page)
8. RAG in chat pipeline:
   - Embed user query → similarity search → inject top-K chunks as `[CONTEXT]` in system prompt
   - Append `Sources:` section to assistant reply when context used
9. `ui/components/documents/chunk_viewer.slint` — visual chunk explorer

**Deliverable:** Full RAG pipeline parity with Electron v0.6.x.

---

### Phase 6 — Artifact System (Week 6)

**Goal:** All artifact types rendered with parity.

**Tasks:**
1. `src/utils/artifact_parser.rs` — detect artifact type from code fence language tag:
   - `react` → WebView React sandbox
   - `html` → WebView HTML sandbox
   - `chart` → native chart (`plotters`) or WebView Recharts
   - `mermaid` → WebView Mermaid bundle
   - `math` → WebView KaTeX bundle
   - `svg` → Slint inline SVG `Image`
   - default → `CodeArtifact` with syntax highlighting
2. **WebView integration** — `wry` crate embedded in a Slint `Rectangle`:
   - Each artifact type gets a preconfigured HTML srcdoc template
   - React template: Babel standalone + React + ReactDOM + Recharts as globals
   - Mermaid template: Mermaid bundle with dark theme
   - KaTeX template: KaTeX bundle + CSS
   - Sandboxed: no external network access (block via `wry` navigation handler)
3. `ui/components/artifacts/code_artifact.slint`:
   - `syntect`-powered colored text spans
   - Language badge, copy button, line numbers
   - "Run" button for Python (Pyodide WebView) / JS (sandbox WebView)
4. `ui/components/artifacts/artifact_container.slint` — wraps artifact in a GlassPanel with title, copy, download, "open in editor" buttons
5. Chart artifact: JSON spec → `plotters` rendering to `slint::Image` (bitmap), or WebView Recharts for full interactivity
6. "Open in editor" — launches a modal with editable code + re-run button (for React/HTML artifacts)
7. Export artifact: "Download as .jsx / .html / .svg" via `rfd` file save dialog

**Deliverable:** Full artifact rendering parity with Electron v0.7.x (kurumi/ tree Phase 7).

---

### Phase 7 — Image Generation Studio (Week 7)

**Goal:** A1111 + ComfyUI parity.

**Tasks:**
1. `src/services/image_gen.rs`:
   - `probe()` — ping A1111 `GET /sdapi/v1/options` and ComfyUI `GET /system_stats`
   - `txt2img()` — `POST /sdapi/v1/txt2img` with full payload (prompt, negative, size, steps, CFG, sampler, seed, checkpoint override)
   - `img2img()` — `POST /sdapi/v1/img2img` with base64 init image + denoising
   - `get_sd_models()` — `GET /sdapi/v1/sd-models`
   - `save_png()` — decode base64 → write to `userData/generated-images/` via `image` crate
   - `KURUMI_A1111_TIMEOUT_MS` env var support
2. `src/ipc/imagegen.rs` — Slint callbacks: txt2img, img2img, probe, save, get-models
3. `ui/pages/imagegen_page.slint` — full studio layout:
   - Prompt + negative prompt textareas
   - Settings panel: size presets, steps slider, CFG slider, sampler dropdown, seed input
   - Style preset buttons (Photorealistic, Anime, etc.)
   - Generate button + progress indicator (% via polling `GET /sdapi/v1/progress`)
   - Generated image preview (Slint `Image` element from base64 decode → `slint::Image::from_rgba8`)
4. `ui/components/imagegen/img2img_panel.slint` — reference image upload + denoising slider
5. `ui/components/imagegen/gallery.slint` — grid of past generations:
   - Load from `userData/generated-images/` on startup
   - Click to expand with prompt metadata overlay
   - Copy prompt, send to img2img, delete, save actions
6. **Toasts** (`ui/components/ui/toast_popup.slint`) — probe/generation/save success and failure notifications
7. ComfyUI: probe only (reachability check), no workflow queue (matches current Electron build)
8. Vitest → Rust unit tests for payload construction (`tests/imagegen_payload_test.rs`)

**Deliverable:** Image generation parity with Electron Phase 8.

---

### Phase 8 — Voice & TTS (Week 8)

**Goal:** Full Cursed Speech feature parity.

**Tasks:**
1. `src/services/stt.rs` — Whisper ONNX STT:
   - Load `whisper-tiny` or `whisper-base` ONNX model via `ort` crate
   - Audio capture via `cpal` crate (cross-platform audio input)
   - Push-to-talk: `Space` key hold starts recording, release → transcribe
   - Runs in dedicated worker thread; transcription result sent to UI via `invoke_from_event_loop`
   - Waveform data streamed to UI for the `CursedWaveform` visualizer
2. `src/services/tts.rs` — OS TTS via `tts` crate:
   - Auto-read assistant responses when enabled
   - Persona voice selection (maps to OS voice names)
   - Settings: Cursed / Whisper / Domain persona voices
3. `ui/components/chat/waveform_visualizer.slint` — real-time crimson waveform using Slint `Canvas` element with audio amplitude data
4. Push-to-talk UI integration in `input_area.slint` — microphone button, waveform overlay
5. Whisper model download prompt (one-time) in Settings if not present
6. `KURUMI_DEBUG_WORKER=1` env flag support for worker stdout mirroring

**Deliverable:** Voice input and TTS parity with Electron Phase 9.

---

### Phase 9 — NVIDIA NIM Cloud Fallback (Week 9)

**Goal:** Seamless local/cloud model switching.

**Tasks:**
1. `src/services/nvidia_nim.rs`:
   - `chat_stream()` — `POST https://integrate.api.nvidia.com/v1/chat/completions` (OpenAI-compatible)
   - `list_models()` — curated list of NIM-available models
   - API key management (stored in encrypted config)
2. Provider abstraction — `src/services/llm_provider.rs`:
   - Trait `LlmProvider` with `chat_stream()` and `list_models()`
   - Implementations: `OllamaProvider`, `NimProvider`
   - Active provider tracked in `AppState`
3. TopBar model switcher extended:
   - Section divider: Local Models / Cloud Models (NIM)
   - Cloud models shown with NIM badge
   - Instant switch preserves conversation context
4. Settings page — NVIDIA NIM section: API key input (masked), model list display, test connection button
5. `src/ipc/settings.rs` — read/write NIM API key (encrypted at rest via OS keyring or `keyring` crate)

**Deliverable:** Cloud fallback parity with Electron Phase 10.

---

### Phase 10 — Polish, Prompts, Personas, Hotkeys (Week 10)

**Goal:** All remaining UX features from Phase 5 of the Electron plan.

**Tasks:**
1. **Prompt Library:**
   - SQLite `prompt_library` table: name, content (with `{{variable}}` placeholders), category
   - `/` command in input triggers an autocomplete popup listing templates
   - Variable substitution dialog
   - Import/export JSON via file dialog
2. **Personas:**
   - SQLite `personas` table: name, system_prompt, model, temperature, tts_voice
   - Persona switcher at conversation start
   - Prebuilt: Code Assistant, Creative Writer, Research Analyst, Tutor, Translator
3. **Multi-model comparison:**
   - Split-pane layout in `chat_page.slint` — run same prompt against 2 models simultaneously
   - Side-by-side streaming response
   - Vote button (stored in DB)
4. **Session memory:**
   - Rolling context: keep last N turns (configurable)
   - Auto-summarize older history: inject compressed summary as system context
5. **Hotkeys** — `global_hotkey` crate or Slint `FocusScope` key handlers:
   - `Ctrl+N` → new chat
   - `Ctrl+K` → model switcher focus
   - `Ctrl+/` → toggle sidebar
   - `Ctrl+Shift+R` → regenerate last
   - `Ctrl+L` → clear chat
   - `Ctrl+E` → export chat
   - `Ctrl+M` → models page
   - `Ctrl+I` → image gen page
   - `Ctrl+F` → search conversations
   - `Escape` → close modal / panel
6. **Export functions** — Markdown, PDF (via `printpdf` crate), JSON
7. **Settings page complete** (`ui/pages/settings_page.slint`):
   - Ollama endpoint URL
   - A1111 / ComfyUI endpoint URL
   - NVIDIA NIM API key
   - Default model, temperature
   - TTS persona selection
   - Theme tweaks (accent color picker)
   - Keyboard shortcuts reference
8. **StatusBar complete** — live GPU VRAM (`nvml-wrapper`), RAM, CPU (`sysinfo` crate), tokens/sec during streaming
9. **System Info page** — full GPU/RAM/Ollama version details, benchmark button

**Deliverable:** Full feature parity with Electron v1.0.0.

---

### Phase 11 — Build, CI & Release (Week 11)

**Tasks:**
1. **GitHub Actions CI** (`.github/workflows/ci.yml`):
   - `cargo fmt --check`
   - `cargo clippy -- -D warnings`
   - `cargo test`
   - `cargo build --release` on Windows / macOS / Linux runners
2. **Cross-platform packaging:**
   - Windows: `cargo-wix` for `.msi` installer, or bundle with NSIS
   - macOS: `.app` bundle via `cargo-bundle`, then `.dmg` with `create-dmg`
   - Linux: `.AppImage` via `appimage-builder`, `.deb` via `cargo-deb`
3. **App icon** — same `assets/icon.png` / `.ico` / `.icns` as Electron build
4. **Self-update** — `self_update` crate polling GitHub Releases
5. **Native module rebuild** — `@lancedb/lancedb` replaced by `lancedb` Rust crate; no ABI rebuild issues
6. **Codesigning** — macOS notarization via `xcrun notarytool`; Windows codesign via Signtool
7. README update for `kurumi-slint` with install instructions, build steps, env flags

---

## 7. Feature-by-Feature Mapping

### 7.1 Chat Interface

| Electron Feature | Slint Implementation |
|---|---|
| Left sidebar 260px | `sidebar.slint` with fixed `width: 260px` |
| Center chat with auto-scroll | `ListView` with `set_current_item` |
| Right RAG panel (collapsible 320px) | `HorizontalLayout` with `visible` property toggle |
| User bubble right-aligned | `alignment: end` in `HorizontalLayout` |
| Assistant bubble left-aligned | `alignment: start` |
| Streaming `▊` cursor | `Timer` toggling opacity of cursor `Rectangle` |
| Copy/regenerate/edit on hover | `HoverArea` reveals `HorizontalLayout` of icon buttons |
| Multiline input auto-grow | `TextInput` in a `ScrollView` with `min-height`/`max-height` |
| `Ctrl+Enter` to send | `FocusScope` key handler |
| Token counter live | `src/utils/token_counter.rs` called on `edited` signal |
| Attachment chips | `HorizontalLayout` of `AttachmentChip` elements |
| Clipboard paste image | `wry` clipboard access or OS clipboard crate |
| Conversation pinning | `pinned` boolean in DB + sorted `VecModel` |
| FTS5 search | `rusqlite` FTS5 query → filtered `VecModel` |
| Branch conversations | DB: copy conversation + messages up to branch point |
| Export chat | `rfd` file save dialog + `printpdf` / Markdown serializer |

### 7.2 Model Management

| Electron Feature | Slint Implementation |
|---|---|
| Model card grid | `GridLayout` of `ModelCard` components |
| Capability badges | `CursedBadge` with color variants |
| Active model glowing border | `border-color` animated via `PropertyAnimation` |
| Pull with layer progress | `VecModel<PullLayer>` + `CursedProgress` bars |
| Delete with confirmation | Custom `Dialog` component |
| Model parameters sliders | `CursedSlider` components bound to `Arc<Mutex<ConvSettings>>` |
| Image checkpoints panel | Separate `Rectangle` section on Models page |

### 7.3 RAG / Documents

| Electron Feature | Slint Implementation |
|---|---|
| Drag & drop upload | `DropArea` element + OS file drop event |
| File type parser routing | `src/services/parse.rs` match on extension |
| ONNX embeddings | `ort` crate in worker thread |
| LanceDB vector search | `lancedb` Rust crate |
| Sources below assistant reply | Extra `Text` elements appended to message bubble |
| Chunk viewer | Scrollable `ListView` of chunk text blocks |

### 7.4 Image Generation

| Electron Feature | Slint Implementation |
|---|---|
| txt2img form | `TextInput` + `CursedSlider` + `CursedSelect` components |
| Generation progress | Poll `GET /sdapi/v1/progress` → `CursedProgress` |
| Image preview | `slint::Image::from_rgba8` from decoded base64 |
| Gallery grid | `GridLayout` of `Image` tiles |
| Img2img upload | `rfd` file open → `Image` preview + denoising slider |
| Save to disk | `image` crate decode + `std::fs::write` |
| Checkpoint override | Dropdown populated from `GET /sdapi/v1/sd-models` |
| Toasts | `ToastPopup` overlay component with auto-dismiss `Timer` |

### 7.5 Artifacts

| Artifact Type | Rendering Method |
|---|---|
| `code` | `syntect` → colored `Text` spans in `CodeArtifact` |
| `react` | `wry` WebView with Babel + React srcdoc |
| `html` | `wry` WebView with sandboxed srcdoc |
| `chart` | `plotters` → `slint::Image` bitmap, OR `wry` WebView Recharts |
| `mermaid` | `wry` WebView with Mermaid JS bundle + dark theme CSS |
| `math` | `wry` WebView with KaTeX bundle |
| `svg` | Slint `Image { source: @image-url(...) }` or inline Path |

### 7.6 Voice & TTS

| Electron Feature | Slint Implementation |
|---|---|
| Whisper ONNX STT | `ort` + `whisper-rs` in worker thread + `cpal` audio |
| Push-to-talk Space key | `FocusScope` on main window |
| Waveform visualizer | `Canvas` element with amplitude data from audio thread |
| Web Speech API TTS | `tts` crate (OS-native: SAPI/AVSpeechSynthesizer/espeak) |
| Persona voice selection | Map persona name to OS voice via `tts` crate |

---

## 8. IPC → Rust Backend Mapping

Every Electron IPC channel maps to a Rust callback registered in `src/main.rs`:

| Electron IPC | Rust Callback | Location |
|---|---|---|
| `ollama:chat` (streaming) | `ui.on_send_message(...)` | `src/ipc/chat.rs` |
| `ollama:list` | `ui.on_list_models(...)` | `src/ipc/models.rs` |
| `ollama:pull` | `ui.on_pull_model(...)` | `src/ipc/models.rs` |
| `ollama:delete` | `ui.on_delete_model(...)` | `src/ipc/models.rs` |
| `ollama:show` | `ui.on_show_model(...)` | `src/ipc/models.rs` |
| `ollama:status` | `ui.on_check_ollama(...)` | `src/ipc/models.rs` |
| `db:conversations:list` | `ui.on_list_conversations(...)` | `src/ipc/chat.rs` |
| `db:conversations:create` | `ui.on_create_conversation(...)` | `src/ipc/chat.rs` |
| `db:conversations:update` | `ui.on_update_conversation(...)` | `src/ipc/chat.rs` |
| `db:conversations:delete` | `ui.on_delete_conversation(...)` | `src/ipc/chat.rs` |
| `db:messages:list` | `ui.on_load_messages(...)` | `src/ipc/chat.rs` |
| `db:messages:insert` | internal (called from chat.rs) | `src/services/database.rs` |
| `rag:index` | `ui.on_index_document(...)` | `src/ipc/rag.rs` |
| `rag:search` | called internally in chat pipeline | `src/ipc/rag.rs` |
| `rag:delete` | `ui.on_delete_document(...)` | `src/ipc/rag.rs` |
| `rag:list` | `ui.on_list_documents(...)` | `src/ipc/rag.rs` |
| `imagegen:probe` | `ui.on_probe_imagegen(...)` | `src/ipc/imagegen.rs` |
| `imagegen:txt2img` | `ui.on_txt2img(...)` | `src/ipc/imagegen.rs` |
| `imagegen:img2img` | `ui.on_img2img(...)` | `src/ipc/imagegen.rs` |
| `imagegen:sd-models` | `ui.on_get_sd_models(...)` | `src/ipc/imagegen.rs` |
| `imagegen:save-image` | `ui.on_save_image(...)` | `src/ipc/imagegen.rs` |
| `store:ollama:search` | `ui.on_search_ollama_library(...)` | `src/ipc/store.rs` |
| `store:hf:search` | `ui.on_search_huggingface(...)` | `src/ipc/store.rs` |
| `system:info` | `ui.on_get_system_info(...)` | `src/ipc/chat.rs` |
| `window:minimize` | `ui.on_minimize(...)` | `src/ipc/window.rs` |
| `window:maximize` | `ui.on_maximize(...)` | `src/ipc/window.rs` |
| `window:close` | `ui.on_close(...)` | `src/ipc/window.rs` |

---

## 9. Database Schema

**Unchanged from the Electron version.** The same SQLite schema is used verbatim (conversations, messages, documents, model_metadata, prompt_library, personas, FTS5 virtual tables). `rusqlite` executes the same DDL on first run.

Migration strategy: if a future schema change is needed, use `rusqlite_migration` crate for versioned migrations.

---

## 10. Dependency List

### `Cargo.toml` (Workspace Root)

```toml
[package]
name = "kurumi-slint"
version = "1.0.0"
edition = "2021"

[dependencies]
# UI
slint = "1.7"

# Async runtime
tokio = { version = "1", features = ["full"] }

# HTTP client (Ollama, A1111, NIM, HuggingFace)
reqwest = { version = "0.12", features = ["json", "stream"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# SQLite
rusqlite = { version = "0.31", features = ["bundled", "vtab", "blob"] }

# Vector store
lancedb = "0.9"
arrow-array = "52"

# ONNX Runtime (embeddings + Whisper)
ort = { version = "2", features = ["cuda", "directml"] }  # optional GPU accel

# File parsing
lopdf = "0.32"           # PDF
docx-rs = "0.4"          # DOCX
calamine = "0.24"        # XLSX/XLS
csv = "1.3"              # CSV
pulldown-cmark = "0.11"  # Markdown

# Syntax highlighting
syntect = "5"

# Image processing
image = "0.25"

# Audio (STT)
cpal = "0.15"
whisper-rs = "0.11"      # whisper.cpp bindings

# TTS
tts = "0.26"

# System info
sysinfo = "0.30"
nvml-wrapper = "0.10"    # NVIDIA GPU stats

# File dialog
rfd = "0.14"

# Config storage
dirs = "5"

# Secrets / keyring
keyring = "2"

# HTML scraping (Ollama library)
scraper = "0.20"

# UUID
uuid = { version = "1", features = ["v4"] }

# Date/time
chrono = { version = "0.4", features = ["serde"] }

# WebView (artifact sandboxing)
wry = "0.42"

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# Self-update
self_update = "0.40"

# PDF export
printpdf = "0.7"

[build-dependencies]
slint-build = "1.7"

[dev-dependencies]
tokio-test = "0.4"
```

---

## 11. Build & Packaging

### Development

```bash
# Install Rust (if not present)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone repo
git clone https://github.com/bhoomik-codes/kurumi-slint
cd kurumi-slint

# Run in dev mode (cargo watch for auto-rebuild)
cargo install cargo-watch
cargo watch -x run

# Run tests
cargo test
```

### Production Builds

```bash
# Current platform
cargo build --release

# Windows (from Linux, cross-compile)
cargo install cross
cross build --release --target x86_64-pc-windows-gnu

# macOS bundle
cargo install cargo-bundle
cargo bundle --release

# Linux AppImage
cargo build --release
# then use appimage-builder tool
```

### CI Workflow (`.github/workflows/ci.yml`)

```yaml
name: CI

on: [push, pull_request]

jobs:
  check:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo fmt --check
      - run: cargo clippy -- -D warnings
      - run: cargo test
      - run: cargo build --release
```

### Environment Flags

| Flag | Purpose |
|---|---|
| `KURUMI_A1111_TIMEOUT_MS` | txt2img/img2img request timeout |
| `KURUMI_A1111_PROBE_MS` | A1111 connectivity probe timeout |
| `KURUMI_DEBUG_WORKER=1` | Mirror embedding/STT worker stdout to main logs |
| `KURUMI_OLLAMA_HOST` | Override Ollama host (default: `http://127.0.0.1:11434`) |

---

## 12. Risk Register & Mitigation

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Slint `backdrop-filter: blur` not supported natively | High | Medium | Use layered translucent `Rectangle` with semi-transparent fill; or ship custom OpenGL shader via Slint FemtoVG backend |
| `wry` WebView not available on all Linux distros | Medium | High | Bundle WebKitGTK as dep; document requirement in README; fallback: render Mermaid/KaTeX as static PNG via headless Chrome |
| `ort` ONNX Runtime native binary size | Medium | Low | Use feature flags to make GPU accel optional; CPU-only default |
| `lancedb` Rust crate API changes | Low | Medium | Pin exact version; write integration tests |
| `cpal` audio input platform differences | Medium | Medium | Test each OS; provide fallback to file-upload STT if mic capture fails |
| Slint `ListView` performance with 1000+ messages | Low | Medium | Virtualized list (Slint ListView is already virtualized); test with large conversation |
| Mermaid/KaTeX WebView startup latency | Medium | Low | Pre-warm WebView on app start; cache rendered outputs |
| Particle background performance | Low | Low | Pure Slint canvas animation is GPU-accelerated; keep particle count ≤40 |
| Cross-compilation for Windows from Linux | Medium | Medium | Use `cross` tool; test in CI on Windows runner |

---

## 13. Development Milestones

| Week | Phase | Key Deliverable |
|---|---|---|
| 1 | Scaffold & Shell | App opens with Cursed Blood theme, frameless window, layout regions |
| 2 | DB + Ollama Core | Streaming chat works, SQLite persistence, model switcher |
| 3 | Chat Polish | Full markdown, sidebar, conversation management, abort |
| 4 | Models & Store | Model cards, pull/delete, HF + Ollama Store browser |
| 5 | RAG Pipeline | PDF/DOCX parsing, LanceDB, knowledge base UI, grounded answers |
| 6 | Artifact System | Code highlighting, WebView sandbox for React/HTML/Mermaid/Math |
| 7 | Image Generation | A1111 txt2img/img2img, gallery, checkpoint picker |
| 8 | Voice & TTS | Whisper STT, push-to-talk, waveform, OS TTS |
| 9 | NVIDIA NIM | Cloud model switching, API key management |
| 10 | Polish & Features | Prompt library, personas, hotkeys, multi-model compare, full settings |
| 11 | Build & Release | CI, packaging (Win/Mac/Linux), auto-updater, README |

**Total estimated timeline: 11 weeks** for a single developer working full-time. Feature parity with Electron v1.0.0 is the explicit goal at the end of Week 10, with Week 11 purely for release infrastructure.

---

## Appendix A: Slint UI Data Flow Pattern

```
// In main.rs — the canonical pattern for all features
let ui = AppWindow::new().unwrap();
let db = Arc::new(Mutex::new(DatabaseService::new()));
let ollama = Arc::new(OllamaService::new());

// Register callback
let ui_handle = ui.as_weak();
let db_clone = db.clone();
let ollama_clone = ollama.clone();

ui.on_send_message(move |message, model, conversation_id| {
    let ui_handle = ui_handle.clone();
    let db = db_clone.clone();
    let ollama = ollama_clone.clone();

    tokio::spawn(async move {
        // 1. Save user message to DB
        db.lock().unwrap().insert_message(&user_msg);

        // 2. Stream from Ollama
        let mut stream = ollama.chat_stream(model, messages).await;

        while let Some(chunk) = stream.next().await {
            let content = chunk.content.clone();
            let ui = ui_handle.clone();

            // 3. Update UI from async context
            slint::invoke_from_event_loop(move || {
                let ui = ui.upgrade().unwrap();
                ui.set_streaming_content(content.into());
            }).unwrap();
        }

        // 4. Save final assistant message
        db.lock().unwrap().insert_message(&assistant_msg);
    });
});

ui.run().unwrap();
```

---

## Appendix B: Glassmorphism in Slint — Exact Technique

Since Slint does not have CSS `backdrop-filter`, the glass effect is achieved by:

1. **Background blur layer**: A `Rectangle` with `background: CursedTheme.bg-glass` (semi-transparent) drawn over the `ParticleBackground`. The particle canvas is blurred using a Gaussian blur applied at the canvas level before compositing — achieving a similar visual to `backdrop-filter: blur(16px)`.

2. **Border vein**: `border-color: CursedTheme.border-glass; border-width: 1px;`

3. **Inset highlight**: A 1px tall `Rectangle` at the top of the panel with `background: rgba(255,255,255,0.05)` to simulate the glass edge catch-light.

4. **Drop shadow glow**: Slint's `drop-shadow-*` properties for the red ambient glow.

5. **Shimmer animation**: A `PropertyAnimation` oscillating the `opacity` of a red-to-purple gradient `Rectangle` overlay (very low opacity, 0.02–0.06) to simulate the `cursedShimmer` keyframe.

This combination produces a visually faithful match to the CSS glassmorphism of the Electron version.

---

*End of KURUMI-SLINT Implementation Plan v1.0*
*Full feature parity target: Electron KURUMI v1.0.0 (all phases 1–10)*
*Generated for use with agentic coding tools (Claude Code, Cursor, etc.)*
