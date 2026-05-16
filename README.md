<div align="center">

```
   ██╗  ██╗██╗   ██╗██████╗ ██╗   ██╗███╗   ███╗██╗    ███████╗██╗     ██╗███╗   ██╗████████╗
   ██║ ██╔╝██║   ██║██╔══██╗██║   ██║████╗ ████║██║    ██╔════╝██║     ██║████╗  ██║╚══██╔══╝
█████╔╝ ██║   ██║██████╔╝██║   ██║██╔████╔██║██║    ███████╗██║     ██║██╔██╗ ██║   ██║
██╔═██╗ ██║   ██║██╔══██╗██║   ██║██║╚██╔╝██║██║    ╚════██║██║     ██║██║╚██╗██║   ██║
██║  ██╗╚██████╔╝██║  ██║╚██████╔╝██║ ╚═╝ ██║██║    ███████║███████╗██║██║ ╚████║   ██║
╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝    ╚══════╝╚══════╝╚═╝╚═╝  ╚═══╝   ╚═╝
```

### **Kinetic Unified Runtime for Universal Model Interaction — Native Edition**

*The last local AI desktop client you'll ever need. Now in pure Rust.*

<br/>

[![Status](https://img.shields.io/badge/status-ACTIVE%20DEVELOPMENT-crimson?style=for-the-badge&color=8B0000)](https://github.com/bhoomik-codes/kurumi-slint)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-black?style=for-the-badge)](https://github.com/bhoomik-codes/kurumi-slint/releases)
[![Slint](https://img.shields.io/badge/Slint-1.7-0075FF?style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xMiAyTDIgN2wxMCA1IDEwLTV6TTIgMTdsOSA1IDktNXYtNWwtOSA1LTktNXoiLz48L3N2Zz4=&logoColor=white)](https://slint.dev)
[![Rust](https://img.shields.io/badge/Rust-1.78+-CE412B?style=for-the-badge&logo=rust&logoColor=white)](https://rustlang.org)
[![Tokio](https://img.shields.io/badge/Tokio-Async-4B9E44?style=for-the-badge)](https://tokio.rs)
[![License](https://img.shields.io/badge/license-MIT-red?style=for-the-badge&color=C41E3A)](LICENSE)

<br/>

> *「 Your data. Your models. Your domain. No browser. No overhead. 」*

<br/>

</div>

---

## What is KURUMI Slint?

**KURUMI Slint** is a complete port of [KURUMI](https://github.com/bhoomik-codes/kurumi) from Electron + React to **Slint + Rust** — a fully native, GPU-accelerated desktop application with zero Chromium runtime overhead.

Every feature of the original is preserved: streaming local LLM chat via Ollama, document RAG, image generation, live artifact rendering, voice I/O, cloud fallback through NVIDIA NIM, and the full "Cursed Blood" neo-glassmorphism aesthetic. The difference is the binary is now a single self-contained native executable, cold-starts in under a second, and consumes a fraction of the memory.

> **Origin:** This is the native rewrite of [kurumi (Electron)](https://github.com/bhoomik-codes/kurumi). For the original JavaScript codebase, visit that repository.

---

## Features

### 💬 Chat Interface

- **Real-time streaming** — tokens appear as they generate, with animated "Summoning from the void..." state
- **Full Markdown rendering** — syntax-highlighted code blocks (Cursed Blood dark theme), tables, lists, blockquotes, math
- **Conversation sidebar** — full history with search (SQLite FTS5), pin/unpin, delete, folder grouping
- **Branch conversations** — fork from any message into a parallel thread
- **Multi-turn memory** — full conversation history sent to model on every message, configurable rolling context
- **Abort generation** — cancel streaming mid-response
- **Export** — Markdown, PDF, and JSON export for any conversation

### ⚡ Interactive Artifact Engine

- **React Components** — live preview of generated React UIs in a sandboxed WebView
- **HTML/CSS Sandboxes** — isolated iframe execution for vanilla web artifacts
- **Mermaid Diagrams** — interactive flowcharts, sequence diagrams, ER models with zoom/pan
- **Math / KaTeX** — precise rendering of complex mathematical expressions
- **Charts** — Recharts-based interactive data visualizations with the Cursed Blood theme
- **Code Execution** — syntax-highlighted code blocks; Python (Pyodide) and JS run in sandbox

### 🖼️ Image Generation Studio

- **Automatic1111** — txt2img and img2img with full parameter control (steps, CFG, sampler, size, seed)
- **Checkpoint override** — select any installed SD checkpoint per generation
- **Img2Img** — reference image upload with denoising strength control
- **Gallery** — persistent grid of all past generations with full prompt metadata
- **ComfyUI** — connectivity probe support

### 🎙️ Cursed Speech

- **Local STT** — Whisper ONNX running in a dedicated worker thread; push-to-talk via `Space`
- **Cursed Waveform** — real-time crimson amplitude visualizer during recording
- **Auto-Read TTS** — responses read aloud via OS-native speech synthesis
- **Persona voices** — Cursed / Whisper / Domain voice presets

### 🧠 Model Management

- **Installed models** — cards showing size, parameters, quantization, context window, capability tags
- **Pull new models** — streaming download progress with per-layer granularity
- **Image checkpoints** — dedicated panel listing Stable Diffusion checkpoints from your WebUI
- **NVIDIA NIM fallback** — seamless switch to cloud-hosted frontier models (Llama 3.1 405B etc.) when local compute is insufficient

### 🛍️ Model Store

- **Dual-source browser** — Ollama Library + HuggingFace Hub simultaneously
- **Catalog scope** — filter toward Language/Chat vs Image/Diffusion models
- **Quantization picker** — all available `.gguf` variants with file sizes per HF repo
- **Direct install** — `hf.co/org/repo:Q4_K_M` pulled with streaming progress
- **Installed detection** — green badge when a model is already local

### 📄 Document Intelligence (RAG)

- **Supported formats** — PDF, DOCX, XLSX, CSV, TXT, Markdown, Images (via Ollama vision)
- **Local embeddings** — `nomic-embed-text` ONNX model runs fully offline
- **LanceDB vector store** — cosine similarity search with Top-K + min-score filtering
- **Grounded answers** — assistant replies include a visible **Sources** section with filename and page
- **Knowledge base manager** — per-document status, chunk count, delete, "Ask this document" mode

### 🎨 "Cursed Blood" Theme

- **Deep void background** `#050305` with floating crimson particle emitters
- **Glassmorphism panels** — layered translucent surfaces with red-vein borders and ambient glow
- **Blood red accent hierarchy** — `#8B0000` → `#C41E3A` → `#FF2244`
- **Animated states** — pulsing glow on active elements, streaming cursor, gradient progress bars
- **Frameless window** — custom title bar with styled minimize/maximize/close controls
- Inspired by the visual language of **Jujutsu Kaisen**

### 🗄️ Storage & Architecture

- **SQLite + FTS5** — all conversations and messages stored locally via `rusqlite`
- **Single native binary** — no Electron, no Node.js, no Chromium; ships as a standalone executable
- **Worker threads** — ONNX embeddings and Whisper STT run in isolated threads, UI never freezes
- **Tokio async runtime** — all HTTP and I/O is fully async; Slint event loop stays responsive

---

## Tech Stack

| Layer | Technology |
|---|---|
| UI Framework | [Slint](https://slint.dev) 1.7 |
| Language | Rust 1.78+ |
| Async Runtime | Tokio |
| LLM Runtime | Ollama (local) via `reqwest` HTTP |
| Cloud LLM | NVIDIA NIM (OpenAI-compatible API) |
| Embeddings / RAG | `ort` (ONNX Runtime) + `lancedb` |
| Image Generation | Automatic1111 REST + ComfyUI probe |
| STT | Whisper ONNX via `whisper-rs` + `cpal` |
| TTS | OS-native via `tts` crate |
| Database | SQLite via `rusqlite` (FTS5) |
| File Parsing | `lopdf`, `docx-rs`, `calamine`, `csv` |
| Markdown | `pulldown-cmark` |
| Syntax Highlighting | `syntect` |
| Artifact Sandbox | `wry` WebView (React, HTML, Mermaid, KaTeX) |
| System Stats | `sysinfo` + `nvml-wrapper` |
| File Dialogs | `rfd` |

---

## Getting Started

### Prerequisites

| Requirement | Notes |
|---|---|
| [Rust](https://rustup.rs) 1.78+ | Install via `rustup` |
| [Ollama](https://ollama.com) | Must be running for chat features |
| [Automatic1111](https://github.com/AUTOMATIC1111/stable-diffusion-webui) | Optional — for image generation |
| [ComfyUI](https://github.com/comfyanonymous/ComfyUI) | Optional — probe only in this build |
| WebKitGTK (Linux only) | `sudo apt install libwebkit2gtk-4.1-dev` |

### Installation

```bash
# Clone the repository
git clone https://github.com/bhoomik-codes/kurumi-slint
cd kurumi-slint

# Build and run
cargo run --release
```

> **First run:** If ONNX embedding models or Whisper are not present, KURUMI will prompt you to download them from Settings before those features activate.

### Linux Dependencies

```bash
# Ubuntu / Debian
sudo apt install \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libssl-dev \
  espeak-ng  # for TTS

# Fedora
sudo dnf install webkit2gtk4.1-devel gtk3-devel openssl-devel espeak-ng
```

### Optional: Connect Ollama on a different host

```bash
KURUMI_OLLAMA_HOST=http://192.168.1.100:11434 cargo run --release
```

---

## Configuration

KURUMI stores its configuration in your OS application data directory:

| Platform | Path |
|---|---|
| Windows | `%APPDATA%\kurumi-slint\config.json` |
| macOS | `~/Library/Application Support/kurumi-slint/config.json` |
| Linux | `~/.config/kurumi-slint/config.json` |

Generated images are saved under `{config_dir}/generated-images/` and vector store data under `{config_dir}/vectorstore/`.

### Environment Flags

| Variable | Default | Description |
|---|---|---|
| `KURUMI_OLLAMA_HOST` | `http://127.0.0.1:11434` | Ollama endpoint |
| `KURUMI_A1111_TIMEOUT_MS` | `120000` | txt2img/img2img request timeout |
| `KURUMI_A1111_PROBE_MS` | `5000` | A1111 connectivity probe timeout |
| `KURUMI_DEBUG_WORKER` | — | Set to `1` to mirror worker thread stdout to main logs |

---

## Optional: NVIDIA NIM Cloud Models

To use large cloud-hosted models when local compute isn't enough:

1. Grab a free API key from [build.nvidia.com](https://build.nvidia.com)
2. Open **Settings → Cloud Models (NVIDIA NIM)**
3. Paste your API key
4. Cloud models (Llama 3.1 405B, etc.) now appear in the model switcher alongside local ones

---

## Building for Production

```bash
# Current platform (optimized)
cargo build --release
# Output: target/release/kurumi-slint (or .exe on Windows)

# Windows cross-compile (from Linux, requires `cross`)
cargo install cross
cross build --release --target x86_64-pc-windows-msvc

# macOS app bundle (requires cargo-bundle)
cargo install cargo-bundle
cargo bundle --release

# Linux AppImage
cargo build --release
# Use appimage-builder; see docs/linux-packaging.md
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+N` | New chat |
| `Ctrl+K` | Focus model switcher |
| `Ctrl+/` | Toggle sidebar |
| `Ctrl+Shift+R` | Regenerate last response |
| `Ctrl+L` | Clear current chat |
| `Ctrl+E` | Export conversation |
| `Ctrl+M` | Models page |
| `Ctrl+I` | Image generation page |
| `Ctrl+F` | Search conversations |
| `Space` (hold) | Push-to-talk voice input |
| `Escape` | Close modal or panel |

---

## Architecture

```
kurumi-slint/
├── ui/               # Slint UI files (.slint) — layout, theming, components
├── src/
│   ├── main.rs       # Entry point: init Slint, start Tokio, register callbacks
│   ├── services/     # Ollama, Database, Embeddings, VectorStore, ImageGen, STT, TTS
│   ├── ipc/          # Callback handlers bridging Slint UI ↔ Rust backend
│   ├── models/       # Serde data structs
│   └── utils/        # Markdown renderer, syntax highlighter, artifact parser
├── assets/           # Fonts, icons, app images
└── tests/            # Integration and unit tests
```

**Data flow:**

```
User interaction (Slint event loop)
    └── Rust callback fires
            └── tokio::spawn(async { HTTP / DB / File I/O })
                    └── slint::invoke_from_event_loop(|| update UI model)
```

No IPC serialization, no renderer process — direct Rust function calls with zero overhead.

---

## vs. KURUMI (Electron)

| | KURUMI Electron | KURUMI Slint |
|---|---|---|
| Runtime | Electron 30 + Chromium | Native OS process |
| Binary size | ~200 MB | ~20 MB |
| Cold start | ~2–4 s | < 1 s |
| Memory (idle) | ~300–500 MB | ~40–80 MB |
| GPU rendering | Chromium compositor | FemtoVG / Skia (Slint) |
| IPC overhead | JSON serialization | Direct Rust fn call |
| Feature parity | ✅ v1.0.0 baseline | ✅ Full parity target |
| Artifact sandbox | Electron `<iframe>` | `wry` WebView |

---

## Roadmap

```
✅ Phase 1  — Slint scaffold, Cursed Blood theme, frameless window
✅ Phase 2  — Ollama IPC bridge, streaming chat, SQLite persistence
✅ Phase 3  — Full chat UI, Markdown rendering, conversation sidebar
✅ Phase 4  — Models page + Model Store (Ollama + HuggingFace live)
✅ Phase 5  — Document Upload & RAG (PDF, DOCX, local vector search)
✅ Phase 6  — Artifact rendering (React, HTML, Mermaid, KaTeX, charts)
✅ Phase 7  — Image Generation Studio (A1111 core + ComfyUI probe)
✅ Phase 8  — Cursed Speech (Whisper ONNX STT + OS TTS)
✅ Phase 9  — NVIDIA NIM cloud model fallback
✅ Phase 10 — Prompt library, personas, hotkeys, multi-model compare
⬜ Phase 11 — Packaging (Win/Mac/Linux installers), auto-updater, release
⬜ Agent Mode — LLM tool use: web search, code execution, file ops
⬜ Canvas Mode — infinite canvas with chat nodes
⬜ Workflow Builder — chain prompts with conditionals
```

---

## Contributing

KURUMI Slint is built in public. Contributions, issues, and ideas are welcome.

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/your-feature`
3. Commit with conventional commits: `git commit -m "feat: add voice waveform"`
4. Push and open a Pull Request

Please follow the existing code style: `cargo fmt` before committing, zero `cargo clippy` warnings, functional Rust with documented public interfaces.

**Running tests:**

```bash
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

---

## Developer Notes

- **Slint live preview** — use the [Slint VS Code extension](https://marketplace.visualstudio.com/items?itemName=Slint.slint) for live `.slint` file preview during UI development
- **Native rebuild** — if you change `ort` or `lancedb` versions and hit ABI errors on Linux, run `cargo clean && cargo build --release`
- **Worker debug** — set `KURUMI_DEBUG_WORKER=1` to mirror embedding and STT worker output to main stdout
- **Artifact WebViews** — `wry` WebViews are used only for sandboxed artifact rendering (React, HTML, Mermaid, KaTeX); all other UI is native Slint with no browser runtime
- **LanceDB data** — vector store lives at `{config_dir}/vectorstore/`; delete this directory to reset the RAG knowledge base

---

## License

MIT — take it, fork it, make it yours.

See [LICENSE](LICENSE) for full text.

---

<div align="center">

<br/>

```
「 Unlimited Void. Unlimited Intelligence. Native Speed. 」
```

<br/>

*Built with obsession. Themed with intention. Powered by open source.*

<br/>

[![Star on GitHub](https://img.shields.io/github/stars/bhoomik-codes/kurumi-slint?style=social)](https://github.com/bhoomik-codes/kurumi-slint)

</div>
