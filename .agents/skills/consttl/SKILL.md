---
name: consttl
description: >-
  Living project blueprint, architecture reference, platform matrix, and build/verification
  runbook for constTL (Rust core + Tauri v2 Desktop/Web + Flutter Mobile). Activate this skill
  whenever planning, implementing, modifying, or updating features, providers, overlays,
  local AI models, or UI in the constTL repository, and keep it updated whenever plans or
  decisions evolve.
---

# constTL Project Skill (Living Reference)

This skill is the single source of truth for how `constTL` is structured, built, tested, and evolved.
**Rule:** Whenever architectural decisions, crate boundaries, provider interfaces, platform support, or milestone progress change, update this file and [`references/roadmap-and-decisions.md`](./references/roadmap-and-decisions.md) before finishing the task.

## Project Identity & Core Specs

- **Goal**: Local-first, zero-login simultaneous interpreting & real-time screen/subtitle translator across **Windows, macOS, Linux, iOS, Android**, and **Web**.
- **Design System**: Read [`DESIGN.md`](../../../DESIGN.md) — aligned with the **Const Design System (Const Harness)** (`#161616` Dark / `#f8f8f8` Light / `#0066ff` live signal accent; zero internal divider lines, zero drop shadows, pure `Inter` sans-serif, Radix `ScrollArea`, Lucide icons, official Const Platform brand mark + `thesvg.org` BYOK provider SVGs; Mobile `liquid_glass_easy` deferred to UI Polish phase).
- **Rules**: Read [`AGENTS.md`](../../../AGENTS.md).

## Monorepo Layout (Target Structure)

```text
ConstTL/
├── AGENTS.md                       # Global project rules (auto-loaded)
├── DESIGN.md                       # Visual & UX specification
├── Cargo.toml                      # Rust workspace root
├── crates/
│   ├── consttl-core/               # CoreEvent, SessionConfig, segment_cap, resampler, SQLite+FTS5, WAV archive
│   ├── consttl-providers/          # BYOK (Gemini, OpenAI, xAI Grok, Deepgram, OpenRouter, ElevenLabs, Custom) + Local + Hybrid
│   ├── consttl-models/             # Download & Play Model Manager (manifest, HTTP Range, SHA-256, HW detect)
│   ├── consttl-audio/              # Native audio capture/playback (WASAPI Loopback, ScreenCaptureKit, PipeWire)
│   ├── consttl-ocr/                # Frame delta + fast local OCR (PaddleOCR ONNX / Windows OCR / Vision)
│   ├── consttl-server/             # Optional Axum HTTP/WS relay, OBS /overlay, 1-to-N QR room, share links
│   └── consttl-ffi/                # flutter_rust_bridge API surface for iOS & Android
├── apps/
│   ├── desktop/                    # Tauri v2 (Windows, macOS, Linux) + floating subtitle & OCR overlays
│   ├── mobile/                     # Flutter (iOS & Android) + liquid_glass_easy + native audio/overlay plugins
│   └── web/                        # React/TS web app (shares UI package with desktop)
└── packages/
    └── ui/                         # Shared React + TypeScript UI components & design tokens
```

## Platform Capability Matrix (Background & Screen Translation)

| Feature | Desktop (Win / Mac / Linux) | Android (Flutter) | iOS (Flutter) |
| :--- | :--- | :--- | :--- |
| **Live Mic Voice Interpreting** | Native (`cpal`) + Rust Core | Native `AudioRecord` + Foreground Service | Native `AVAudioEngine` + `AVAudioSession` |
| **Background Audio → New Subtitles** | **Full**: WASAPI Loopback (Win) / ScreenCaptureKit (Mac) / PipeWire (Linux) + Always-on-Top Overlay | **Full (non-DRM)**: `AudioPlaybackCapture` (`MediaProjection`) + `SYSTEM_ALERT_WINDOW` | **Partial (Apple Sandbox)**: ReplayKit Broadcast Extension + **Picture-in-Picture (PiP)** subtitle renderer / Live Activity |
| **Screen OCR → Overwrite Existing Subtitles** | **Full**: WGC / ScreenCaptureKit / PipeWire region capture + Frame Diff + Local OCR + Opaque Cover Box | **Full (non-DRM)**: `MediaProjection` region capture + Local OCR + `SYSTEM_ALERT_WINDOW` cover box | **Limited**: ReplayKit + PiP caption (cannot draw over arbitrary coordinates) or In-App Player / Screenshot Shortcut |
| **Local AI ("Download & Play")** | Full (Lite / Balanced / Pro packs, CPU/CUDA/Vulkan/Metal) | Lite pack on-device + Hybrid / Remote Server | Lite pack on-device (strict RAM cap) + Hybrid / Remote Server |

## Installed External Skills & Local Tooling

- **Installed globally / built-in**: Flutter & Dart official skills (`flutter-*`, `dart-*`), `frontend-design`, `design-taste-frontend`, `apple-design`, `gemini-live-api-dev`, `react-best-practices`, Context7 MCP.
- **Installed in `.agents/skills/` (from `skills.sh`)**:
  - Rust (`actionbook/rust-skills`): `coding-guidelines`, `domain-web`, `domain-ml`, `m01-ownership`, `m06-error-handling`, `m07-concurrency`, `unsafe-checker`.
  - Tauri v2 (`full-stack-skills/tauri-skills`): `tauri`, `tauri-concept`, `tauri-config`, `tauri-ipc`, `tauri-security`, `tauri-window`, `tauri-app-global-shortcut`, `tauri-app-system-tray`, `tauri-app-positioner`.

## Build & Verification Runbook

```powershell
# Rust workspace (format, strict clippy, unit tests)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Desktop frontend (TypeScript strict + Vite build)
pnpm desktop:build

# Mobile Flutter (run from host terminal for pub.dev access & iOS/Android platform scaffolding)
cd apps/mobile
flutter create --platforms=android,ios .
flutter pub get
dart analyze
flutter test
```

## Vertical-Slice Execution Workflow

Always build **Backend/Rust Core + UI together** in runnable slices (detailed status in [`references/roadmap-and-decisions.md`](./references/roadmap-and-decisions.md)):

1. **Slice 0 (Foundation & Scaffolding)**: Cargo workspace (`consttl-core`, `consttl-providers`, `consttl-models`, `consttl-audio`, `consttl-ocr`, `consttl-server`, `consttl-ffi`) + Tauri v2 Desktop shell (`apps/desktop`) & Flutter Mobile shell (`apps/mobile`) rendering the `#070708`/`#FFFFFF`/`#2F71E3` theme + `liquid_glass_easy` floating controls + Rust IPC/FFI bridge wired up.
2. **Slice 1 (BYOK Cloud + Zero-Login)**: Secure OS Keychain key storage + Gemini Live & OpenAI Realtime adapters + live Mic capture + TTS playback + SQLite History & SRT/VTT export in both Desktop & Mobile.
3. **Slice 2 (Background Audio + Floating Subtitle Overlay)**: Windows WASAPI Loopback / macOS ScreenCaptureKit / Linux PipeWire + Desktop Always-on-Top click-through overlay + Android `AudioPlaybackCapture` & overlay + iOS PiP/ReplayKit.
4. **Slice 3 (Screen OCR Real-Time Subtitle Replace)**: Region selector + frame-delta watcher + fast local OCR + opaque cover-box subtitle replacer on Desktop & Android.
5. **Slice 4 (Local "Download & Play" AI + Hybrid Mode)**: `consttl-models` resumable downloader + SHA-256 + HW auto-detect + Silero VAD + Sherpa-ONNX/Whisper + local NMT/GGUF + Kokoro/Piper TTS + Mix & Match UI.
6. **Slice 5 (Server, OBS Overlay, 1-to-N QR Rooms & Web App)**: `consttl-server` (Axum), OBS `/overlay`, optional PIN/token sharing, and standalone Web frontend reusing `packages/ui`.

## Pre-Commit Audit & Commit Workflow (MANDATORY)

Before creating any Git commit for a change or vertical slice, always execute this audit in order:

1. **Diff & Secret Hygiene Check**:
   - Inspect `git status --short` and `git diff --stat`.
   - Confirm no API keys, `.env` files, SQLite `.db` files, `.wav` recordings, or build outputs are staged.
2. **Quality & Test Verification**:
   - Rust: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
   - Desktop: `pnpm desktop:build`.
   - Mobile: `dart analyze` & `flutter test` (when Flutter packages are synced on host).
3. **Living Docs Sync**:
   - Update this `SKILL.md` if crate layout, commands, or provider contracts changed.
   - Append ADRs and update milestone status in [`references/roadmap-and-decisions.md`](./references/roadmap-and-decisions.md).
   - Sync any visual token/layout changes to [`DESIGN.md`](../../../DESIGN.md).
4. **Commit**:
   - Commit cleanly with a Conventional Commit message (e.g., `feat(slice-1b): add BYOK realtime streaming adapters and orchestrator`).
   - Repository remote: `https://github.com/alifconstantine/ConstTL.git`.
