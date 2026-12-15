# constTL — Design System & Visual Language (`DESIGN.md`)

> **Aesthetic Direction**: *Precision Optical Clarity*. A calm, high-contrast studio instrument built for live speech and video reading — zero visual clutter, razor-sharp bilingual typography, tactile cobalt-blue focus cues, and fluid glass control surfaces that stay out of the way of captions.

---

## 1. Color System

### Brand Accent (Shared Across Modes)
| Token | Hex | Usage |
| :--- | :--- | :--- |
| `--accent-primary` | `#2F71E3` | Primary CTA (Start Interpreting, active language pill, active tab, links, focus ring) |
| `--accent-hover` | `#245EC7` | Desktop hover / pressed highlight (Light) |
| `--accent-bright` | `#528BFF` | High-legibility text/icon accent on `#070708` dark surfaces |
| `--accent-soft` | `rgba(47, 113, 227, 0.14)` | Selected pill fill, active speaker tint, subtle active badge |
| `--accent-glow` | `rgba(47, 113, 227, 0.32)` | Live mic pulse halo & active floating glass border highlight |

### Dark Mode (Default for Studio / Video Overlay)
| Token | Hex / Value | Usage |
| :--- | :--- | :--- |
| `--bg-canvas` | `#070708` | Main app canvas / scaffold background |
| `--bg-surface-1` | `#0E1014` | Sidebar, cards, settings panels, history list |
| `--bg-surface-2` | `#161922` | Elevated cards, popovers, dropdowns, active row |
| `--bg-surface-3` | `#1F2430` | Hover state, secondary button fill |
| `--border-subtle` | `#1E222D` | Dividers, hairline card strokes |
| `--border-strong` | `#2E3446` | Focused inputs, active glass edge |
| `--text-primary` | `#F5F7FA` | Translated captions (primary focus), headings |
| `--text-secondary` | `#9BA3B4` | Source captions, metadata, timestamps |
| `--text-muted` | `#636B7E` | Disabled states, placeholders, hints |

### Light Mode (Default for Daytime / Daylight Reading)
| Token | Hex / Value | Usage |
| :--- | :--- | :--- |
| `--bg-canvas` | `#FFFFFF` | Main app canvas / scaffold background |
| `--bg-surface-1` | `#F6F8FB` | Sidebar, cards, settings panels |
| `--bg-surface-2` | `#EDF1F7` | Elevated containers, secondary buttons |
| `--bg-surface-3` | `#E3E9F2` | Hover state, segmented control track |
| `--border-subtle` | `#E6EAF0` | Dividers, hairline strokes |
| `--border-strong` | `#CBD4E1` | Focused inputs, interactive edges |
| `--text-primary` | `#0B0D12` | Translated captions (primary focus), headings |
| `--text-secondary` | `#4E586B` | Source captions, metadata, timestamps |
| `--text-muted` | `#8792A6` | Disabled states, placeholders |

### Semantic Status Colors
| State | Dark Mode | Light Mode | Meaning |
| :--- | :--- | :--- | :--- |
| **Live / Recording** | `#EF4444` | `#DC2626` | Active microphone / live capture dot |
| **Connected / Ready** | `#22C55E` | `#16A34A` | Local model ready / provider connected |
| **Warning / Silence** | `#F59E0B` | `#D97706` | Mic muted / silence > 5s / slow network |
| **Local Badge** | `#2F71E3` (soft tint) | `#2F71E3` (soft tint) | Running on-device (offline/private) |
| **Cloud BYOK Badge** | `#8B5CF6` (soft tint) | `#7C3AED` (soft tint) | Running via user's BYOK cloud API |

---

## 2. Typography & Bilingual Legibility

Live captions must be scannable in under 200ms while someone is speaking or a video is playing.

- **UI & Latin Sans**: `Inter` / `Plus Jakarta Sans` (Desktop/Web), `SF Pro` (iOS/macOS), `Roboto` / `Inter` (Android).
- **Multilingual / CJK Fallback**: `Noto Sans` (SC / JP / KR / Arabic) so mixed-script captions (`ID`, `EN`, `JA`, `ZH`, `KO`) never jump baseline heights.
- **Monospace (Timestamps, Latency, Logs)**: `JetBrains Mono` / `SF Mono` with `tabular-nums`.

### Caption Hierarchy
- **Translated Text (Primary)**: Larger, higher contrast (`--text-primary`), weight `500–600`, line-height `1.45`.
- **Source Text (Secondary)**: Slightly smaller (`0.85x`), `--text-secondary`, weight `400`, positioned cleanly above or beside the translation.
- **In-progress Draft Tokens**: Subtle opacity (`0.78`) transitioning smoothly to `1.0` on `*_done` finalization — zero layout jitter or aggressive reflow.

---

## 3. Layout & Geometry

- **Spacing Scale**: Strict 4px grid (`4, 8, 12, 16, 20, 24, 32, 48`).
- **Corner Radii**:
  - Cards & Panels: `16px` (Desktop), `20px` (Mobile)
  - Inputs & Buttons: `10px–12px`
  - Floating Control Pills / Docks: `9999px` (full capsule / superellipse)
  - Subtitle Overlay Bars: `14px`
- **Brand Logos (`thesvg.org`)**: All BYOK providers display official SVG brand marks stored locally in `packages/ui/src/assets/providers/` and `apps/mobile/assets/providers/` (`gemini.svg`, `openai.svg`, `grok.svg`, `deepgram.svg`, `openrouter.svg`, `elevenlabs.svg`, `custom.svg`).
- **UI Delivery Phasing (ADR-007)**: First deliver clean **Luna Translator parity layouts** (Header Bar + Controls Card + `ORIGINAL` / `TRANSLATION` Caption Card + Action Footer + History & BYOK Settings) on both Desktop Tauri and Mobile Flutter using `#070708` Dark / `#FFFFFF` Light / `#2F71E3` Blue. **Liquid Glass (`liquid_glass_easy`)** on Flutter Mobile is deferred to the dedicated **UI Polish Phase** after core functionality is complete.
  1. App opens straight into the **Live Interpreting Workspace** — no login wall.
  2. Top compact bar shows: **Mode Switcher** (`Voice` · `Background Audio` · `Screen OCR` · `Conversation`), **Engine Pill** (`Local` / `BYOK` / `Hybrid`), and **Settings / Models** button.
  3. If no API key or local model is configured yet, an unobtrusive inline chip offers **"Download Local Pack (1-Click)"** or **"Add BYOK API Key"**.

---

## 4. Platform-Specific Visual Patterns

### A. Mobile (Flutter — iOS & Android) with Liquid Glass (`liquid_glass_easy`)
Following Apple's optical separation between **Content Layer** and **Floating Control Layer**:
- **Content Layer (Flat & Fast)**: Transcript streams, history lists, model manager cards, and settings sit on clean solid `#070708` (Dark) or `#FFFFFF` (Light) canvases. **Never wrap scrolling list items in refractive shaders.**
- **Floating Control Layer (`liquid_glass_easy`)**:
  - **Bottom Action Dock**: Floating superellipse glass capsule holding the **Primary Record / Stop button (`#2F71E3` / `#EF4444`)**, **TTS Mute/Speed**, and **Mode Switch**.
  - **Floating Language Pill**: Top compact glass pill (`EN ⇄ ID`) with instant swap animation.
  - **Face-to-Face Split Mode**: Top half rotated `180°` for the other speaker; shared glass divider pill in the center showing active speaker waveform and Auto-LID badge.
- **Performance Guardrail**:
  - Always place an opaque colored background (`#070708` / `#FFFFFF`) beneath `LiquidGlassView`.
  - Provide **"Reduce Glass / Battery Saver"** in Settings (and auto-fallback on low-RAM devices or while running Local AI models on-device) that swaps refractive shaders for lightweight translucent surfaces (`rgba(14, 16, 20, 0.86)` + subtle border).

### B. Desktop (Tauri v2 — Windows, macOS, Linux)
- **Main Studio Window**: Clean 2-column layout (collapsible left rail: `Live`, `Background / Overlay`, `History`, `Models`, `Settings`; main canvas: live bilingual transcript + compact audio meter + bottom dock).
- **Floating Subtitle Overlay Window (Always-on-Top)**:
  - **Audio Caption Mode** *(for videos without subtitles, Zoom/Meet, streams)*:
    - Frameless, transparent, draggable bar with customizable opacity (`60%–92%` on `#070708`), font size (`16px–36px`), bilingual vs translation-only toggle, and **Click-Through Lock** (hotkey e.g. `Ctrl+Shift+L` / `Cmd+Shift+L` so clicks pass straight to the video/game underneath).
  - **Screen OCR Replace Mode** *(overwriting existing foreign subtitles on screen)*:
    - User drags a dashed `#2F71E3` **Region Selector** over the video's subtitle area (or picks a target window).
    - Once active, the dashed frame hides and `constTL` renders an **opaque or high-density frosted cover box (`rgba(7, 7, 8, 0.94)`)** directly over the detected subtitle bounding box so the original English/Japanese subtitle is cleanly hidden and replaced by crisp translated text — with zero flicker when the subtitle hasn't changed.
    - Hovering over a tiny corner handle (or pressing hotkey) reveals quick controls: Pause, Re-select Region, Switch to Audio Mode, Opacity, Close.

### C. Local Model Manager ("Download & Play") UI
- Present **3 clear preset cards** at the top before individual components:
  1. **Lite Pack** *(~300–450 MB · CPU & Mobile friendly)*
  2. **Balanced Pack** *(~1.2–1.8 GB · Recommended for most laptops)*
  3. **Pro Pack** *(~3.5–4.5 GB · GPU accelerated / highest accuracy)*
- Auto-highlight the hardware-recommended pack with a `#2F71E3` **"Recommended for your device"** pill.
- Each download card displays: real-time progress bar (`#2F71E3`), downloaded/total MB, speed, ETA, Pause/Resume button, SHA-256 verified checkmark, and 1-click Delete.

---

## 5. Accessibility & Motion

- **Contrast**: Minimum WCAG AA (`4.5:1`) for all UI text; minimum `7:1` (AAA) for translated live captions in both `#070708` dark and `#FFFFFF` light modes.
- **Motion**: Purposeful, snappy micro-interactions (`150–220ms`, `cubic-bezier(0.2, 0.8, 0.2, 1)`). Respect OS `prefers-reduced-motion` / Flutter `MediaQuery.disableAnimations`.
- **Keyboard First (Desktop)**: Every live action has a shortcut (`Space` pause/resume, `M` mute TTS, `Ctrl/Cmd+Shift+S` toggle floating overlay, `Ctrl/Cmd+Shift+O` toggle OCR region capture, `Ctrl/Cmd+Shift+L` lock click-through).
