# constTL — Roadmap & Living Decisions Log

> Keep this file updated chronologically whenever requirements, tech stack choices, or slice statuses change.

## Current Milestone Status

| Slice | Scope (Backend + UI Together) | Status |
| :--- | :--- | :--- |
| **Slice 0** | Cargo workspace (`consttl-core`, `consttl-providers`, `consttl-models`, `consttl-audio`, `consttl-ocr`, `consttl-server`, `consttl-ffi`) + Tauri v2 Desktop shell + Flutter Mobile shell (`liquid_glass_easy`) + theme & bridge setup (no Demo mode) | `Done (Scaffold Verified)` |
| **Slice 1** | **Done (1A + 1B + 1C)**: OS Keychain, SQLite+FTS5, WAV archive & timestamp audio seek, SRT/VTT/TXT export, 7 BYOK providers + `thesvg.org` logos, Gemini Live + OpenAI/Grok/Custom Realtime + Deepgram/OpenRouter/ElevenLabs adapters, Multi-Target `SessionOrchestrator` (`SegmentCap`, 1.2s flush), `consttl-audio` native `cpal` Mic capture + 5s silence detector, Face-to-Face Any-to-Any turn-taking, and Mobile Kotlin/Swift audio bridge plugins | `Done` |
| **Slice 2** | Background System Audio Capture + Floating Bilingual Subtitles (Win WASAPI, Mac ScreenCaptureKit, Linux PipeWire, Android Overlay, iOS PiP) | `Planned` |
| **Slice 3** | Real-Time Screen / Subtitle OCR Replace (Region selector + frame diff + local OCR + opaque cover box) | `Planned` |
| **Slice 4** | Local "Download & Play" Model Manager (Lite/Balanced/Pro packs, resumable download, SHA-256, HW detect) + Local Pipeline + Hybrid Mix & Match | `Planned` |
| **Slice 5** | Optional `consttl-server` (Axum), OBS `/overlay`, 1-to-N QR Broadcast Rooms, Share Links, and standalone Web App (`apps/web`) | `Planned` |

---

## Architecture Decision Records (ADR)

### ADR-001 (2026-12-15): Rust Core + Tauri v2 Desktop/Web + Flutter Mobile
- **Context**: Need 5 OS targets (Windows, macOS, Linux, iOS, Android) + Web later, with low-latency audio, system audio loopback, and embedded local AI models.
- **Decision**: Migrate from Luna-Translator's Go backend to a shared **Rust** Cargo workspace (`consttl-*`). Build Desktop (and later Web via shared `packages/ui`) with **Tauri v2 (React/TS)**. Build Mobile (iOS & Android) with **Flutter** + `flutter_rust_bridge` + `liquid_glass_easy`.
- **Rationale**: Single high-performance Rust core with zero GC pauses and clean native FFI; Tauri gives first-class desktop overlays + 90% UI reuse for Web; Flutter gives flagship mobile UX without maintaining separate Kotlin + Swift UI codebases.

### ADR-002 (2026-12-15): Zero-Login Local-First Security Model
- **Context**: Luna-Translator requires a workspace password login because it is web-server-first.
- **Decision**: No login screen for local Desktop/Mobile usage. Store BYOK keys in OS Keychain/Keystore. Only enable PIN/one-time token auth when the user explicitly activates remote features (LAN server, OBS overlay, 1-to-N QR rooms).

### ADR-003 (2026-12-15): Dual Mode (BYOK + Local "Download & Play") + Hybrid Pipeline
- **Context**: Users want both zero-GPU BYOK cloud APIs and zero-setup offline local models without installing Python/Ollama/CUDA manually.
- **Decision**: Embed ONNX/GGML runtimes directly in Rust with an in-app Model Manager offering preset packs (Lite / Balanced / Pro), resumable downloads, SHA-256 verification, and hardware recommendations. Support mixing local and cloud stages in Hybrid mode.

### ADR-004 (2026-12-15): Background Audio Subtitles & Real-Time Screen OCR Replace
- **Context**: Users want to watch foreign videos either without subtitles (generate live subtitles from audio) or with existing foreign subtitles (visually overwrite them with translated subtitles in real time).
- **Decision**: Support two overlay pipelines sharing the same translator core:
  1. **Audio Caption Overlay**: System audio capture → VAD/ASR/MT → translucent floating caption bar.
  2. **Screen OCR Replace Overlay**: Region screen capture → fast pixel-delta check → local OCR → MT → opaque cover box directly over the original subtitle bounding box.
- **Platform Note**: Fully supported on Windows/macOS/Linux and Android (non-DRM apps). On iOS, Apple's sandbox blocks arbitrary system-wide overlays, so background subtitles use ReplayKit Broadcast + Picture-in-Picture (PiP) canvas rendering.

### ADR-005 (2026-12-15): Brand Visual Palette & Liquid Glass Policy
- **Decision**: Dark mode `#070708`, Light mode `#FFFFFF`, Primary Accent Blue `#2F71E3`. On Flutter mobile, use `liquid_glass_easy` exclusively on floating control chrome (never on scrolling transcript items) with a "Reduce Glass" performance fallback.

### ADR-006 (2026-12-15): No User-Facing Demo / Simulation Mode
- **Decision**: Skip user-facing Demo/Simulation mode. Users configure BYOK Cloud keys or download a Local pack directly. Keep deterministic unit/integration test doubles strictly inside Rust/TS/Dart test suites.

### ADR-007 (2026-12-15): Expanded BYOK Lineup with `thesvg.org` Brand Marks & Luna-Parity UI First
- **BYOK Providers**: Support **Google Gemini**, **OpenAI**, **xAI Grok** (excluding Groq), **Deepgram**, **OpenRouter**, **ElevenLabs**, and **Custom Provider** (user-defined OpenAI-compatible URL/model/protocol), each displaying brand SVGs sourced from `https://thesvg.org/`.
- **UI Phasing**: Deliver core interpreting workflows first, deferring Flutter `liquid_glass_easy` refractive shaders to the dedicated Mobile UI Polish phase.

### ADR-008 (2026-12-15): Alignment with Const Design System (Const Harness) & Const Platform Brand Identity
- **Context**: The initial Slice 1 UI felt cluttered and visually inconsistent with the rest of the Const Platform ecosystem.
- **Decision**: Align `constTL` Desktop (`apps/desktop`) and Mobile (`apps/mobile`) directly with the **Const Design System** used in **Const Harness** (`D:\Code\Platform\const`):
  - **Studio Monochrome Palette**: Dark `#161616` canvas, `#222222` panels/docks, `#2b2b2b` sidebar/inputs, `#383838` outer hairlines, `#ffffff` crisp reading ink, `#d4d4d4` chrome ink, `#969696` muted text; Light `#f8f8f8` canvas, `#ffffff` panels/sidebar, `#f4f4f6` fields, `#e2e2e4` hairlines, `#161616` ink; `#0066ff` strictly for live executing status, switches, and focus.
  - **Structural Craft Rules**: Collapsible `224px` Studio Sidebar + borderless top toolbar + centered reading canvas + floating bottom Composer Dock; zero internal horizontal divider lines (`border-b`/`hr`/`divide-y`), zero drop shadows on panels, pure self-hosted `Inter` sans-serif (`tabular-nums`, no `font-mono` on UI chrome), Radix `ScrollArea` everywhere, Lucide vector icons only.
  - **Brand Logo**: Replace placeholder dots/icons with the official **Const Platform** geometric mark (`const-logo-dark-transparent.png`, `const-logo-light-transparent.png`, `icon.ico`, `icon.png`).
