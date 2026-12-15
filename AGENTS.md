# constTL — Engineering & Agent Guidelines

> **Project**: `constTL` — Local-first, cross-platform simultaneous interpreting (real-time speech-to-speech, background audio captions, and real-time screen/subtitle OCR overlay) supporting both **BYOK Cloud** and **Local "Download & Play"** AI pipelines.

---

## 1. Core Product Principles

1. **Zero-Login, Local-First**:
   - Users open the app and start translating immediately. No account, no mandatory workspace password, no telemetry.
   - BYOK API keys are stored exclusively in OS-native secure storage (Windows Credential Manager, macOS Keychain, Linux Secret Service, Android Keystore, iOS Keychain) — never in plaintext config or exposed to webviews.
   - Optional authentication (auto-generated PIN / one-time token / QR) is enabled **only** when the user explicitly turns on remote features (LAN Server, OBS `/overlay`, or 1-to-N QR Room Broadcast).
2. **Dual Engine + Hybrid Mix & Match**:
   - **BYOK Cloud**: Multi-provider End-to-End Realtime (OpenAI Realtime, Google Gemini Live) + modular cloud pipeline (ASR / LLM-MT / TTS).
   - **Local "Download & Play"**: Embedded ONNX/GGML runtimes inside Rust (Silero VAD, Sherpa-ONNX / Whisper, GGUF/NMT translation, Kokoro/Piper TTS, PaddleOCR / OS OCR) with resumable HTTP Range downloads, SHA-256 verification, and hardware auto-detection.
   - **Hybrid**: Any stage (`VAD → ASR → MT → TTS` or `Capture → OCR → MT → Overlay`) can mix local and cloud providers.
   - **No Demo/Simulation Mode**: Users go straight into real BYOK Cloud or Local "Download & Play" pipelines (internal automated tests may use unit test doubles, but there is no user-facing Demo/Simulation mode).
3. **Full-Scenario Real-Time Translation**:
   - **Voice Interpreting**: Live solo captions + TTS (up to 3 target languages) and any-to-any face-to-face turn-taking with Auto-LID (including full Indonesian `id` support).
   - **Background Audio Subtitles**: Capture system/app audio in the background and generate live floating subtitles when a video/stream/meeting has no captions.
   - **Real-Time Screen / Subtitle Replace (OCR)**: Watch a screen region, detect frame deltas, run fast local OCR, and render a replacement subtitle box directly over original foreign captions (or text) in real time.

---

## 2. Architecture & Target Platforms

| Layer | Technology | Target Platforms |
| :--- | :--- | :--- |
| **Shared Core & Local AI** | **Rust** (Cargo Workspace: `consttl-core`, `consttl-providers`, `consttl-models`, `consttl-audio`, `consttl-ocr`, `consttl-server`) | Embedded in Desktop & Mobile + standalone binary/Docker server |
| **Desktop App** | **Tauri v2** (React + TypeScript + Rust) | Windows (WASAPI Loopback + WGC), macOS (ScreenCaptureKit), Linux (PipeWire/PulseAudio) |
| **Mobile App** | **Flutter** + `flutter_rust_bridge` + `liquid_glass_easy` + thin native audio/overlay plugins (Kotlin/Swift) | Android (`AudioPlaybackCapture` + `SYSTEM_ALERT_WINDOW`), iOS (`AVAudioEngine` + ReplayKit/PiP) |
| **Web App** *(Final Phase)* | **React + TypeScript** (shared UI components with Desktop Tauri) | Modern browsers + OBS `/overlay` + 1-to-N QR listener rooms |

### Audio & Event Contracts (Non-Negotiable)
- **Canonical Input Audio Format**: `16 kHz`, mono, signed 16-bit little-endian PCM (`PCM16 LE`), ~20 ms frames (`320` samples / `640` bytes). All provider-specific resampling (e.g., `16 → 24 kHz` for OpenAI) happens inside `consttl-providers`.
- **Unified Event Stream**: Every provider (cloud, local, hybrid, OCR) emits normalized `CoreEvent` variants (`source_update`, `source_done`, `translation_update`, `translation_done`, `audio_config`, `audio_chunk`, `ocr_frame`, `state`, `error`).
- **Storage**: Embedded **SQLite** (with FTS5 full-text search) + archived `input.wav` / `output-<lang>.wav`. Never dump all history into a monolithic `state.json`.
- **Streaming Reliability**: Always enforce configurable `MAX_SEGMENT_SECONDS` (default 45s) on continuous audio and trailing zero-PCM flush (~1.2s) on Stop so final utterances are never clipped.

---

## 3. Execution Strategy: Vertical Slices (UI + Backend Together)

We build **UI and Backend/Core in parallel per milestone**, never as disconnected silos:
- Every slice must be **runnable and verifiable end-to-end** (e.g., Rust core + Desktop/Mobile UI working together on real BYOK first, then Background/OCR overlays, then Local Download & Play).
- Keep platform-specific hacks isolated inside dedicated adapter crates/plugins (`consttl-audio`, `consttl-ocr`, Flutter native platform channels).

---

## 4. Design System Enforcement

Always follow [`DESIGN.md`](./DESIGN.md), aligned with the **Const Design System (Const Harness)** studio monochrome language:
- **Dark Mode Canvas**: `#161616` (Sidebar & Fields: `#2b2b2b`, Panels: `#222222`, Hairlines: `#383838`, Crisp Reading Ink: `#ffffff`)
- **Light Mode Canvas**: `#f8f8f8` (Panels & Sidebar: `#ffffff`, Fields: `#f4f4f6`, Hairlines: `#e2e2e4`, Reading Ink: `#161616`)
- **Signal Accent**: `#0066ff` (strictly for live interpreting indicators, active switches, mic meter, and active focus — never decorative noise)
- **Strict Craft Rules**: Zero internal divider lines (`border-b`/`hr`/`divide-y`), zero drop shadows on panels, pure `Inter` sans-serif (`tabular-nums` for times/counts, no `font-mono` on UI chrome), Radix `ScrollArea` for all scrollable desktop panes, Lucide icons only, and official Const Platform geometric brand mark.
- **Mobile Liquid Glass (`liquid_glass_easy`)**: Deferred to UI Polish phase; when applied, use **only** on floating control chrome (record dock, bottom navigation pill, language switcher) — never on scrollable transcript list items — with a "Reduce Glass / Performance Mode" fallback.

---

## 5. Living Project Skill Rule (MANDATORY)

This repository maintains a living project skill at [`.agents/skills/consttl/SKILL.md`](./.agents/skills/consttl/SKILL.md) and its decision/progress log at [`.agents/skills/consttl/references/roadmap-and-decisions.md`](./.agents/skills/consttl/references/roadmap-and-decisions.md).

**Whenever you:**
- Change an architectural decision, crate layout, provider contract, or UI pattern,
- Add/remove a major feature or platform capability, or
- Complete a milestone / vertical slice,

**You MUST update `.agents/skills/consttl/SKILL.md` and/or `references/roadmap-and-decisions.md` in the same task** so future sessions always operate with accurate, up-to-date project context.

---

## 6. Code Quality, Pre-Commit Audit & Git Workflow (MANDATORY)

Every meaningful change or completed slice **MUST be audited BEFORE committing**:
1. **Security & Hygiene Audit**: Verify `git status` and `git diff` contain zero secrets (`.env`, API keys, tokens), zero build caches (`/target`, `node_modules`, `dist`), and zero unlicensed model weights/audio datasets.
2. **Automated Verification Gates**:
   - **Rust**: Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`. Avoid `.unwrap()` in production audio/network paths.
   - **TypeScript / Tauri**: Run `pnpm desktop:build` (`tsc --noEmit && vite build`), typed Tauri commands, minimal Tauri v2 capability scopes.
   - **Flutter**: Run `dart analyze` and `flutter test` whenever mobile code changes (or note host verification if sandbox proxy blocks `pub.dev`).
3. **Living Skill Sync**: Confirm `.agents/skills/consttl/SKILL.md` and `references/roadmap-and-decisions.md` reflect any architectural or milestone updates.
4. **Commit**: Only after the audit passes cleanly, stage files selectively and create a clear Conventional Commit (`feat(...)`, `fix(...)`, `chore(...)`, `docs(...)`).
5. **Documentation Lookups**: Use Context7 MCP for up-to-date API docs (`tauri`, `axum`, `flutter_rust_bridge`, `ort`, `cpal`, etc.) rather than guessing evolving APIs.
