import { useEffect, useState } from "react";
import type {
  ProviderDescriptor,
  TranslationMode,
  WorkspaceBootstrap,
} from "@consttl/ui/types";
import { getWorkspaceBootstrap } from "./api";
import { HistoryView } from "./components/HistoryView";
import { ProviderLogo } from "./components/ProviderLogo";
import { SettingsView } from "./components/SettingsView";

type AppTab = "live" | "history" | "settings";

const CAPTURE_MODES: { id: TranslationMode; label: string }[] = [
  { id: "voice", label: "Mic" },
  { id: "background_audio", label: "System Audio" },
  { id: "screen_ocr", label: "Screen OCR" },
  { id: "conversation", label: "Face-to-Face" },
];

const TTS_RATES = [0.75, 1.0, 1.25, 1.5];

export function App() {
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const [tab, setTab] = useState<AppTab>("live");
  const [bootstrap, setBootstrap] = useState<WorkspaceBootstrap | null>(null);
  const [selectedProviderId, setSelectedProviderId] = useState<string>("gemini");
  const [settingsFocusProvider, setSettingsFocusProvider] = useState<string | undefined>(undefined);
  const [mode, setMode] = useState<TranslationMode>("voice");
  const [sourceLang, setSourceLang] = useState<string>("auto");
  const [targetLangs, setTargetLangs] = useState<string[]>(["id"]);
  const [muted, setMuted] = useState(false);
  const [ttsRate, setTtsRate] = useState<number>(1.0);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    void getWorkspaceBootstrap().then((data) => {
      setBootstrap(data);
      const firstReady = data.providers.find((p) => p.configured);
      if (firstReady) setSelectedProviderId(firstReady.id);
    });
  }, []);

  function handleProviderUpdated(updated: ProviderDescriptor) {
    setBootstrap((prev) => {
      if (!prev) return prev;
      return {
        ...prev,
        providers: prev.providers.map((p) => (p.id === updated.id ? updated : p)),
      };
    });
  }

  function toggleTargetLang(code: string) {
    setTargetLangs((prev) => {
      if (prev.includes(code)) {
        return prev.length > 1 ? prev.filter((c) => c !== code) : prev;
      }
      if (prev.length >= 3) return [...prev.slice(1), code];
      return [...prev, code];
    });
  }

  if (!bootstrap) {
    return (
      <div className="loading-screen">
        <span className="brand-dot" />
        <span>Loading constTL workspace…</span>
      </div>
    );
  }

  const byokProviders = bootstrap.providers.filter((p) => p.engine === "byok");
  const activeProvider =
    byokProviders.find((p) => p.id === selectedProviderId) ?? byokProviders[0];

  return (
    <div className="luna-shell">
      {/* Header Bar — Luna Translator layout */}
      <header className="luna-header">
        <div className="header-left">
          <div className="row-center">
            <span className="brand-dot" />
            <span className="brand-title">{bootstrap.appName}</span>
            <span className="pill pill-accent">Desktop</span>
          </div>
          <span className="header-subtitle">
            Local-first real-time simultaneous interpreting &amp; screen translation
          </span>
        </div>

        <nav className="header-tabs" aria-label="Primary navigation">
          <button
            type="button"
            className={`tab-btn ${tab === "live" ? "active" : ""}`}
            onClick={() => setTab("live")}
          >
            Live
          </button>
          <button
            type="button"
            className={`tab-btn ${tab === "history" ? "active" : ""}`}
            onClick={() => setTab("history")}
          >
            History
          </button>
          <button
            type="button"
            className={`tab-btn ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
          >
            Providers &amp; Settings
          </button>
        </nav>

        <div className="header-actions">
          <button
            type="button"
            className="ghost-btn"
            onClick={() => setMuted((m) => !m)}
            title="Mute / Unmute translated audio (M)"
          >
            {muted ? "Audio Muted" : "Audio On"}
          </button>
          <button
            type="button"
            className="ghost-btn"
            onClick={() => setTheme((prev) => (prev === "dark" ? "light" : "dark"))}
          >
            {theme === "dark" ? "Light" : "Dark"}
          </button>
        </div>
      </header>

      <main className="luna-body">
        {tab === "live" && (
          <div className="live-layout">
            {/* Luna Controls Card */}
            <section className="luna-card controls-card">
              <div className="control-row">
                <div className="control-group">
                  <span className="field-label">Provider</span>
                  <div className="chip-row">
                    {byokProviders.map((p) => (
                      <button
                        key={p.id}
                        type="button"
                        className={`provider-chip ${selectedProviderId === p.id ? "selected" : ""}`}
                        onClick={() => setSelectedProviderId(p.id)}
                      >
                        <ProviderLogo brandIcon={p.brandIcon} size={15} />
                        <span>{p.displayName}</span>
                        <span className={`mini-dot ${p.configured ? "ready" : ""}`} />
                      </button>
                    ))}
                  </div>
                </div>

                <div className="control-group">
                  <span className="field-label">Input / Scenario</span>
                  <div className="segmented">
                    {CAPTURE_MODES.map((m) => (
                      <button
                        key={m.id}
                        type="button"
                        className={`seg-btn ${mode === m.id ? "active" : ""}`}
                        onClick={() => setMode(m.id)}
                      >
                        {m.label}
                      </button>
                    ))}
                  </div>
                </div>
              </div>

              <div className="control-row">
                <label className="inline-select">
                  <span className="field-label">Source</span>
                  <select value={sourceLang} onChange={(e) => setSourceLang(e.target.value)}>
                    <option value="auto">Auto Detect (Auto-LID)</option>
                    {bootstrap.languages.map((l) => (
                      <option key={l.code} value={l.code}>
                        {l.name} ({l.nativeName})
                      </option>
                    ))}
                  </select>
                </label>

                <div className="control-group grow">
                  <span className="field-label">Target Languages (up to 3)</span>
                  <div className="chip-row">
                    {bootstrap.languages.slice(0, 8).map((l) => (
                      <button
                        key={l.code}
                        type="button"
                        className={`lang-chip ${targetLangs.includes(l.code) ? "selected" : ""}`}
                        onClick={() => toggleTargetLang(l.code)}
                      >
                        {l.code.toUpperCase()} · {l.name}
                      </button>
                    ))}
                  </div>
                </div>
              </div>
            </section>

            {/* Luna Transcript Card (ORIGINAL / Divider / TRANSLATION) */}
            <section className="luna-card transcript-card">
              <div className="caption-block">
                <span className="caption-label">ORIGINAL</span>
                <p className="caption-source">
                  {activeProvider?.configured
                    ? `Ready to capture ${mode.replace("_", " ")} audio with ${activeProvider.displayName}. Realtime streaming adapters activate in Sub-Slice 1B.`
                    : `Configure your ${activeProvider?.displayName ?? "provider"} API key in Providers & Settings to start live simultaneous interpreting.`}
                </p>
              </div>

              <hr className="caption-divider" />

              <div className="caption-block">
                <span className="caption-label accent">
                  TRANSLATION ({targetLangs.map((t) => t.toUpperCase()).join(" · ")})
                </span>
                <p className="caption-translation muted">
                  Live translated captions and translated speech audio will appear here.
                </p>
              </div>
            </section>

            {/* Luna Action Footer */}
            <footer className="action-footer">
              <div className="row-center">
                {activeProvider && !activeProvider.configured ? (
                  <button
                    type="button"
                    className="primary-btn"
                    onClick={() => {
                      setSettingsFocusProvider(activeProvider.id);
                      setTab("settings");
                    }}
                  >
                    Configure {activeProvider.displayName} Key →
                  </button>
                ) : (
                  <button type="button" className="primary-btn" disabled>
                    Start Interpreting (Streaming lands in Sub-Slice 1B)
                  </button>
                )}
              </div>

              <div className="row-center">
                <span className="field-label">TTS Speed</span>
                <div className="segmented">
                  {TTS_RATES.map((r) => (
                    <button
                      key={r}
                      type="button"
                      className={`seg-btn ${ttsRate === r ? "active" : ""}`}
                      onClick={() => setTtsRate(r)}
                    >
                      {r}x
                    </button>
                  ))}
                </div>
              </div>
            </footer>
          </div>
        )}

        {tab === "history" && <HistoryView />}

        {tab === "settings" && (
          <SettingsView
            providers={bootstrap.providers}
            modelPacks={bootstrap.modelPacks}
            recommendedPack={bootstrap.recommendedPack}
            initialProviderId={settingsFocusProvider}
            onProviderUpdated={handleProviderUpdated}
          />
        )}
      </main>
    </div>
  );
}
