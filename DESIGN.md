# constTL — Design System & Visual Language (`DESIGN.md`)

> **Aesthetic Direction**: Aligned with the **Const Design System (Const Harness)** — austere, dark-calibrated **Studio Monochrome**. Deep focus, zero visual clutter, zero internal divider lines, zero drop shadows on workspace panels, razor-sharp pure white (`#ffffff`) bilingual captions on `#161616` matte surfaces, and surgical Electric Blue (`#0066ff`) reserved strictly for live/executing signals.

---

## 1. Brand Identity & Logo

- **Brand Mark**: Adopts the official **Const Platform** geometric isometric arch mark (`const-logo-dark-transparent.png` for Dark Mode, `const-logo-light-transparent.png` for Light Mode, and `icon.ico` / `icon.png` for OS taskbar & app launchers), paired with the clean `constTL` wordmark.
- **Provider Marks**: All 7 BYOK Cloud providers display official SVG brand logos from `thesvg.org`, stored locally in `packages/ui/src/assets/providers/` and `apps/mobile/assets/providers/` (`gemini`, `openai`, `grok`, `deepgram`, `openrouter`, `elevenlabs`, `custom`).

---

## 2. Color System (Const Design System Tokens)

### Dark Mode (Primary — Studio Monochrome)
| Role | Token | Hex / Value | Usage |
| :--- | :--- | :--- | :--- |
| **Canvas (Level 0)** | `--bg-canvas` | `#161616` | Main reading workbench & viewport canvas |
| **Action Chip (Level 1)** | `--bg-chip` | `#1b1b1b` | Standalone pill controls & toolbar chips (`hover: #252528`) |
| **Surface / Panel (Level 1)** | `--bg-surface-1` | `#222222` | Floating cards, settings panels, bottom control dock, headers |
| **Sidebar / Field (Level 2)** | `--bg-surface-2` | `#2b2b2b` | Left Studio Sidebar (`224px`), input fields, secondary buttons (`hover: #383838`) |
| **Interactive Hover (Level 3)** | `--bg-surface-3` | `#383838` | Hovered sidebar items, active segmented pills, hovered inputs |
| **Hairline** | `--border-subtle` | `#383838` | Outer 1px boundary on floating cards, dialogs, and inputs only |
| **Chip Hairline** | `--border-chip` | `#2e2e2e` | Subtle 1px boundary on standalone toolbar chips |
| **Ink Bright** | `--text-bright` | `#ffffff` | Primary reading text, translated captions, active headings & nav items |
| **Ink Primary** | `--text-primary` | `#d4d4d4` | Secondary interface chrome, sidebar labels, source captions, unhovered icons |
| **Text Muted** | `--text-muted` | `#969696` | Timestamps, metadata, descriptions, keyboard hints |
| **Text Faint** | `--text-faint` | `#5d5d5d` | Placeholders, disabled labels, inactive chevrons |
| **Primary CTA Fill** | `--cta-bg` / `--cta-ink` | `#ffffff` / `#161616` | High-contrast monochrome primary action button (`hover: #e5e5e5`) |
| **Signal Accent** | `--accent-primary` | `#0066ff` | Strictly reserved for live interpreting indicator, active switches, live mic level, focus highlights |

### Light Mode (Studio Light)
| Role | Token | Hex / Value | Usage |
| :--- | :--- | :--- | :--- |
| **Canvas (Level 0)** | `--bg-canvas` | `#f8f8f8` | Main reading workbench canvas |
| **Action Chip (Level 1)** | `--bg-chip` | `#f4f4f6` | Toolbar pills & standalone action chips (`hover: #ebebf0`) |
| **Surface / Panel (Level 1)** | `--bg-surface-1` | `#ffffff` | Floating cards, settings panels, bottom control dock |
| **Sidebar / Field (Level 2)** | `--bg-surface-2` | `#ffffff` / `#f4f4f6` | Studio Sidebar (`#ffffff`), inputs & secondary buttons (`#f4f4f6`, `hover: #e5e5e8`) |
| **Interactive Hover (Level 3)** | `--bg-surface-3` | `#e8e8ec` | Hovered sidebar items, active segmented buttons |
| **Hairline** | `--border-subtle` | `#e2e2e4` | Outer 1px structural boundary on panels & inputs |
| **Chip Hairline** | `--border-chip` | `#e5e5e8` | Subtle 1px boundary on toolbar pills |
| **Ink Bright** | `--text-bright` | `#161616` | Primary reading text, translated captions, active headings |
| **Ink Primary** | `--text-primary` | `#404040` | Secondary interface chrome, source captions, nav items |
| **Text Muted** | `--text-muted` | `#737373` | Timestamps, descriptions, metadata |
| **Text Faint** | `--text-faint` | `#a3a3a3` | Placeholders, disabled text |
| **Primary CTA Fill** | `--cta-bg` / `--cta-ink` | `#161616` / `#ffffff` | Monochrome primary action button (`hover: #2b2b2b`) |
| **Signal Accent** | `--accent-primary` | `#0066ff` | Live interpreting indicator, active switches, mic level |

### Semantic Status Colors
| State | Dark Mode | Light Mode | Meaning |
| :--- | :--- | :--- | :--- |
| **Live / Stop Action** | `#ef4444` | `#dc2626` | Active microphone stop CTA & recording pulse |
| **Configured / Ready** | `#22c55e` | `#16a34a` | Provider key saved in OS Keychain / local pack verified |
| **Warning / Silence** | `#f59e0b` | `#d97706` | Mic silence > 5s / connection warning |

---

## 3. Non-Negotiable Const Harness Rules

1. **Zero Internal Divider Lines**: NEVER use `border-b`, `border-t`, `<hr />`, or `divide-y` inside headers, cards, toolbars, popovers, or transcript panels. Visual grouping is achieved exclusively via surface elevation (`#161616` → `#222222` → `#2b2b2b`) and whitespace.
2. **Zero Drop Shadows**: Do NOT apply `box-shadow` / `drop-shadow` to internal panels, cards, or floating docks. Crisp `1px` hairlines (`#383838` / `#e2e2e4`) and tonal contrast define all edges.
3. **Pure Sans-Serif (`Inter`)**: Use self-hosted `@fontsource/inter` across all UI chrome, buttons, pills, metadata, and timestamps. NEVER apply `font-mono` to UI badges, pills, buttons, or timestamps — use `font-variant-numeric: tabular-nums` instead. Reserve monospace strictly for literal endpoints/keys/code.
4. **Mandatory Custom Scrollbars (`@radix-ui/react-scroll-area`)**: Never expose raw Windows/Chromium native scrollbars (`overflow-y: auto`). Wrap all scrollable regions in Radix `ScrollArea` with thin hover-revealed thumbs.
5. **Zero Default Browser Focus Outlines**: Suppress default Chromium amber/yellow rings on dialogs and cards; show subtle neutral focus rings (`1px solid #969696` / `#737373`) strictly on `:focus-visible`.
6. **Lucide Vector Icons Only (`lucide-react`)**: Never use raw emojis or ad-hoc Unicode arrows as UI icons. Empty states display clean `lucide-react` icons inside `16px`-rounded squircles (`#2b2b2b` fill + `#383838` hairline).
7. **Impeccable Operate Craft Floor**:
   - No eyebrows/kickers above headings.
   - No nested cards inside cards.
   - Comfortable reading measure (`65–75ch`) for live bilingual transcripts.
   - Consistent button and input height/radius vocabulary (`8px` controls, `12px` inner blocks, `16px` floating panels/docks).

---

## 4. Layout Architecture

### A. Desktop (Tauri v2 — Const Harness Shell)
- **Left Studio Sidebar (`224px`, collapsible via `PanelLeft` icon)**:
  - Surface `#2b2b2b` (Dark) / `#ffffff` (Light), zero harsh inner dividers.
  - Brand lockup at top: official Const geometric mark + `constTL` title + collapse toggle.
  - Primary navigation items (`Live Interpreting`, `Face-to-Face`, `History`, `Providers & Keys`, `Local Models`).
  - Bottom utility footer: Audio Mute toggle (`M`) and Dark/Light theme switcher.
- **Borderless Top Toolbar (`44px`, zero `border-b`)**:
  - Compact `#1b1b1b` pill controls (`#2e2e2e` hairline) for Active Provider (with `thesvg.org` SVG), Input Mode (`Mic`, `Face-to-Face`, `System Audio`, `Screen OCR`), Microphone Device selector, and Live state signal dot (`#0066ff` / `#ef4444`).
- **Reading Workbench (`#161616` Canvas + Radix `ScrollArea`)**:
  - **Live Interpreting**: Calm, centered reading column with secondary `#d4d4d4` source text above crisp `#ffffff` (`20px–22px`, `line-height: 1.5`) translated captions (supporting up to 3 simultaneous target columns). Anchored bottom **Const Composer Dock** (`#222222` container, `16px` radius, `#383838` hairline) containing language pills, live mic level bar (`#0066ff`), primary Start/Stop button, Stream 16 kHz WAV button, and TTS speed stepper (`0.75x–1.5x`).
  - **History**: Master-detail layout inside Radix `ScrollArea` — FTS5 search field (`#2b2b2b`), clean borderless session list, and right detail canvas with WAV track selector, `<audio>` player, click-to-seek timestamp rows, and `.SRT` / `.VTT` / `.TXT` export actions.
  - **Providers & Settings**: Const Harness master-detail settings surface — left provider selector with `thesvg.org` logos + ready indicator; right borderless configuration panel (`#222222`) for OS Keychain API key, model, endpoint, voice, protocol, and glossary.

### B. Mobile (Flutter — iOS & Android)
- Mirrors the exact Const Design System palette (`#161616` dark canvas, `#222222` panels, `#2b2b2b` inputs/pills, `#383838` hairlines, `#ffffff` reading ink, `#0066ff` live signal; `#f8f8f8` / `#ffffff` light mode) and official Const brand logo asset (`assets/brand/const-logo-*-transparent.png`).
- **Liquid Glass (`liquid_glass_easy`) Policy (Deferred to UI Polish Phase)**: When enabled in the Mobile polish pass, apply exclusively to floating control chrome (record dock, language switcher, bottom pill) — never on scrolling transcript lists — with a "Reduce Glass / Battery Saver" fallback.

### C. Floating Overlays (Slices 2 & 3)
- **Audio Caption Overlay**: Frameless, draggable `#161616` translucent capsule (`88%–94%` opacity, `1px solid #383838`) with crisp `#ffffff` captions and Click-Through Lock (`Ctrl/Cmd+Shift+L`).
- **Screen OCR Replace Overlay**: `#0066ff` dashed region selector that transitions into a clean opaque `#161616` cover box over original foreign subtitles with zero flicker.

---

## 5. Accessibility & Motion

- **Contrast**: Minimum WCAG AA (`4.5:1`) for all interface controls; AAA (`>12:1`) for `#ffffff` translated captions on `#161616` dark canvas.
- **Motion**: Crisp micro-interactions (`150–200ms`, `cubic-bezier(0.16, 1, 0.3, 1)`). Respect `prefers-reduced-motion` and Flutter `MediaQuery.disableAnimations`.
- **Keyboard Shortcuts**: `M` toggles TTS mute; `Space` switches active speaker turn in Face-to-Face mode; `Esc` dismisses popovers.
