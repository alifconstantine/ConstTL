import { useEffect, useRef, useState, type ChangeEvent } from "react";
import type {
  AudioDeviceInfo,
  CoreEvent,
  ProviderDescriptor,
  SessionState,
  TranslationMode,
  WorkspaceBootstrap,
} from "@consttl/ui/types";
import {
  cancelLiveSession,
  getWorkspaceBootstrap,
  listAudioDevices,
  startLiveSession,
  stopLiveSession,
  streamLiveWav,
  subscribeCoreEvents,
} from "./api";
import { HistoryView } from "./components/HistoryView";
import { ProviderLogo } from "./components/ProviderLogo";
import { SettingsView } from "./components/SettingsView";
import { PcmStreamPlayer } from "./lib/pcmPlayer";

type AppTab = "live" | "history" | "settings";
type ConversationSide = "side_a" | "side_b";

const CAPTURE_MODES: { id: TranslationMode; label: string }[] = [
  { id: "voice", label: "Mic" },
  { id: "conversation", label: "Face-to-Face" },
  { id: "background_audio", label: "System Audio" },
  { id: "screen_ocr", label: "Screen OCR" },
];

const TTS_RATES = [0.75, 1.0, 1.25, 1.5];

function arrayBufferToBase64(buf: ArrayBuffer): string {
  const bytes = new Uint8Array(buf);
  let binary = "";
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunkSize));
  }
  return btoa(binary);
}

export function App() {
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const [tab, setTab] = useState<AppTab>("live");
  const [bootstrap, setBootstrap] = useState<WorkspaceBootstrap | null>(null);
  const [audioDevices, setAudioDevices] = useState<AudioDeviceInfo[]>([]);
  const [selectedMicId, setSelectedMicId] = useState<string>("");
  const [selectedProviderId, setSelectedProviderId] = useState<string>("gemini");
  const [settingsFocusProvider, setSettingsFocusProvider] = useState<string | undefined>(undefined);
  const [mode, setMode] = useState<TranslationMode>("voice");

  // Solo mode languages
  const [sourceLang, setSourceLang] = useState<string>("auto");
  const [targetLangs, setTargetLangs] = useState<string[]>(["id"]);

  // Face-to-Face any-to-any turn-taking languages
  const [langA, setLangA] = useState<string>("id");
  const [langB, setLangB] = useState<string>("en");
  const [activeSide, setActiveSide] = useState<ConversationSide>("side_a");

  const [muted, setMuted] = useState(false);
  const [ttsRate, setTtsRate] = useState<number>(1.0);

  // Live session streaming & mic telemetry state
  const [sessionState, setSessionState] = useState<SessionState>("idle");
  const [micLevel, setMicLevel] = useState<number>(0);
  const [micSilenceWarning, setMicSilenceWarning] = useState<boolean>(false);
  const [sourceCommitted, setSourceCommitted] = useState<string[]>([]);
  const [sourceDraft, setSourceDraft] = useState<string>("");
  const [translationsCommitted, setTranslationsCommitted] = useState<Record<string, string[]>>({});
  const [translationsDraft, setTranslationsDraft] = useState<Record<string, string>>({});
  const [audioChunksCount, setAudioChunksCount] = useState<number>(0);
  const [liveError, setLiveError] = useState<string | null>(null);

  const playerRef = useRef<PcmStreamPlayer | null>(null);
  const wavInputRef = useRef<HTMLInputElement | null>(null);

  if (!playerRef.current) {
    playerRef.current = new PcmStreamPlayer();
  }

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    playerRef.current?.setMuted(muted);
  }, [muted]);

  useEffect(() => {
    playerRef.current?.setPlaybackRate(ttsRate);
  }, [ttsRate]);

  // Luna-style keyboard shortcuts: M mute/unmute, Space switches turn in Face-to-Face
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      const target = e.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      if (e.key.toLowerCase() === "m" && !e.ctrlKey && !e.metaKey && !e.altKey) {
        setMuted((prev) => !prev);
      }
      if (e.code === "Space" && mode === "conversation") {
        e.preventDefault();
        setActiveSide((prev) => (prev === "side_a" ? "side_b" : "side_a"));
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [mode]);

  useEffect(() => {
    void getWorkspaceBootstrap().then((data) => {
      setBootstrap(data);
      const firstReady = data.providers.find((p) => p.configured);
      if (firstReady) setSelectedProviderId(firstReady.id);
    });
    void listAudioDevices().then((devices) => {
      setAudioDevices(devices);
      const defMic = devices.find((d) => d.kind === "microphone" && d.isDefault);
      if (defMic) setSelectedMicId(defMic.id);
    });
  }, []);

  useEffect(() => {
    let cleanup = () => {};
    void subscribeCoreEvents((ev: CoreEvent) => {
      switch (ev.type) {
        case "state":
          setSessionState(ev.state);
          if (ev.state === "finished" || ev.state === "idle" || ev.state === "error") {
            setMicLevel(0);
            setMicSilenceWarning(false);
          }
          break;
        case "mic_level":
          setMicLevel(ev.level);
          setMicSilenceWarning(ev.silenceWarning);
          break;
        case "source_update":
          setSourceDraft(ev.text);
          break;
        case "source_done":
          setSourceCommitted((prev) => [...prev, ev.text]);
          setSourceDraft("");
          break;
        case "translation_update":
          setTranslationsDraft((prev) => ({ ...prev, [ev.targetLanguage]: ev.text }));
          break;
        case "translation_done":
          setTranslationsCommitted((prev) => ({
            ...prev,
            [ev.targetLanguage]: [...(prev[ev.targetLanguage] ?? []), ev.text],
          }));
          setTranslationsDraft((prev) => ({ ...prev, [ev.targetLanguage]: "" }));
          break;
        case "audio_config":
          playerRef.current?.setSampleRate(ev.sampleRate);
          break;
        case "audio_chunk":
          setAudioChunksCount((c) => c + 1);
          playerRef.current?.enqueueBase64Pcm16(ev.pcmBase64);
          break;
        case "error":
          setLiveError(`${ev.code}: ${ev.message}`);
          break;
      }
    }).then((unlisten) => {
      cleanup = unlisten;
    });
    return () => cleanup();
  }, []);

  function resetLiveTranscript() {
    setSourceCommitted([]);
    setSourceDraft("");
    setTranslationsCommitted({});
    setTranslationsDraft({});
    setAudioChunksCount(0);
    setMicLevel(0);
    setMicSilenceWarning(false);
    setLiveError(null);
    playerRef.current?.reset();
  }

  function effectiveLanguages(): { source: string; targets: string[] } {
    if (mode === "conversation") {
      return activeSide === "side_a"
        ? { source: langA, targets: [langB] }
        : { source: langB, targets: [langA] };
    }
    return { source: sourceLang, targets: targetLangs };
  }

  async function handleStartMicSession() {
    resetLiveTranscript();
    setSessionState("connecting");
    const { source, targets } = effectiveLanguages();
    try {
      await startLiveSession({
        providerId: selectedProviderId,
        mode,
        sourceLanguage: source,
        targetLanguages: targets,
        enableTts: !muted,
        deviceId: selectedMicId || null,
        useMicrophone: true,
      });
    } catch (err) {
      setSessionState("error");
      setLiveError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleSwitchTurn() {
    const nextSide: ConversationSide = activeSide === "side_a" ? "side_b" : "side_a";
    setActiveSide(nextSide);
    if (sessionState === "running") {
      await stopLiveSession();
      const source = nextSide === "side_a" ? langA : langB;
      const target = nextSide === "side_a" ? langB : langA;
      setSessionState("connecting");
      try {
        await startLiveSession({
          providerId: selectedProviderId,
          mode: "conversation",
          sourceLanguage: source,
          targetLanguages: [target],
          enableTts: !muted,
          deviceId: selectedMicId || null,
          useMicrophone: true,
        });
      } catch (err) {
        setSessionState("error");
        setLiveError(err instanceof Error ? err.message : String(err));
      }
    }
  }

  async function handleStopSession() {
    setSessionState("draining");
    try {
      await stopLiveSession();
    } catch (err) {
      setLiveError(err instanceof Error ? err.message : String(err));
      setSessionState("error");
    }
  }

  async function handleCancelSession() {
    await cancelLiveSession();
    playerRef.current?.reset();
    setMicLevel(0);
    setMicSilenceWarning(false);
    setSessionState("idle");
  }

  async function handleWavFileSelected(e: ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (!file) return;
    resetLiveTranscript();
    setSessionState("connecting");
    const { source, targets } = effectiveLanguages();
    try {
      const buf = await file.arrayBuffer();
      const wavBase64 = arrayBufferToBase64(buf);
      await startLiveSession({
        providerId: selectedProviderId,
        mode,
        sourceLanguage: source,
        targetLanguages: targets,
        enableTts: !muted,
        sessionTitle: file.name.replace(/\.wav$/i, ""),
        useMicrophone: false,
      });
      await streamLiveWav(wavBase64, true);
      await stopLiveSession();
    } catch (err) {
      setLiveError(err instanceof Error ? err.message : String(err));
      setSessionState("error");
      await cancelLiveSession();
    }
  }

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
  const microphones = audioDevices.filter((d) => d.kind === "microphone");
  const activeProvider =
    byokProviders.find((p) => p.id === selectedProviderId) ?? byokProviders[0];
  const isBusy =
    sessionState === "connecting" ||
    sessionState === "running" ||
    sessionState === "draining";
  const displayTargets = effectiveLanguages().targets;

  return (
    <div className="luna-shell">
      <header className="luna-header">
        <div className="header-left">
          <div className="row-center">
            <span className="brand-dot" />
            <span className="brand-title">{bootstrap.appName}</span>
            <span className="pill pill-accent">Desktop</span>
            {sessionState !== "idle" && (
              <span className={`pill ${sessionState === "running" ? "pill-ready" : ""}`}>
                {sessionState.toUpperCase()}
              </span>
            )}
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
                        disabled={isBusy}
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
                        disabled={isBusy}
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
                  <span className="field-label">Microphone Device</span>
                  <select
                    value={selectedMicId}
                    disabled={isBusy}
                    onChange={(e) => setSelectedMicId(e.target.value)}
                  >
                    <option value="">System Default Microphone</option>
                    {microphones.map((d) => (
                      <option key={d.id} value={d.id}>
                        {d.name} {d.isDefault ? "(Default)" : ""}
                      </option>
                    ))}
                  </select>
                </label>

                {mode === "conversation" ? (
                  <div className="turn-bar grow">
                    <label className="inline-select">
                      <span className="field-label">Speaker A</span>
                      <select
                        value={langA}
                        disabled={isBusy}
                        onChange={(e) => setLangA(e.target.value)}
                      >
                        {bootstrap.languages.map((l) => (
                          <option key={l.code} value={l.code}>
                            {l.name} ({l.nativeName})
                          </option>
                        ))}
                      </select>
                    </label>

                    <button
                      type="button"
                      className="ghost-btn turn-switch-btn"
                      onClick={() => void handleSwitchTurn()}
                      title="Switch active speaker turn (Space)"
                    >
                      {activeSide === "side_a"
                        ? `${langA.toUpperCase()} → ${langB.toUpperCase()} (Switch ⇄)`
                        : `${langB.toUpperCase()} → ${langA.toUpperCase()} (Switch ⇄)`}
                    </button>

                    <label className="inline-select">
                      <span className="field-label">Speaker B</span>
                      <select
                        value={langB}
                        disabled={isBusy}
                        onChange={(e) => setLangB(e.target.value)}
                      >
                        {bootstrap.languages.map((l) => (
                          <option key={l.code} value={l.code}>
                            {l.name} ({l.nativeName})
                          </option>
                        ))}
                      </select>
                    </label>
                  </div>
                ) : (
                  <>
                    <label className="inline-select">
                      <span className="field-label">Source</span>
                      <select
                        value={sourceLang}
                        disabled={isBusy}
                        onChange={(e) => setSourceLang(e.target.value)}
                      >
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
                            disabled={isBusy}
                            className={`lang-chip ${targetLangs.includes(l.code) ? "selected" : ""}`}
                            onClick={() => toggleTargetLang(l.code)}
                          >
                            {l.code.toUpperCase()} · {l.name}
                          </button>
                        ))}
                      </div>
                    </div>
                  </>
                )}
              </div>

              {/* Live Mic Level Meter */}
              {isBusy && (
                <div className="mic-meter-row">
                  <span className="field-label">Mic Level</span>
                  <div className="mic-meter-track">
                    <div
                      className="mic-meter-fill"
                      style={{ width: `${Math.round(micLevel * 100)}%` }}
                    />
                  </div>
                </div>
              )}
            </section>

            {micSilenceWarning && (
              <div className="warn-banner">
                No microphone speech detected for 5 seconds — check your selected input device or OS
                microphone mute switch.
              </div>
            )}

            {liveError && <div className="error-banner">{liveError}</div>}

            {/* Luna Transcript Card */}
            <section className="luna-card transcript-card">
              <div className="caption-block">
                <div className="row-between">
                  <span className="caption-label">
                    {mode === "conversation"
                      ? `ORIGINAL (${activeSide === "side_a" ? "SPEAKER A" : "SPEAKER B"})`
                      : "ORIGINAL"}
                  </span>
                  {audioChunksCount > 0 && (
                    <span className="meta-line">
                      TTS chunks: {audioChunksCount}
                      {muted ? " (muted)" : ""}
                    </span>
                  )}
                </div>
                <p className="caption-source">
                  {sourceCommitted.length === 0 && !sourceDraft ? (
                    activeProvider?.configured ? (
                      `Ready with ${activeProvider.displayName}. Click Start Microphone or stream a 16 kHz PCM16 WAV file.`
                    ) : (
                      `Configure your ${activeProvider?.displayName ?? "provider"} API key in Providers & Settings to start live simultaneous interpreting.`
                    )
                  ) : (
                    <>
                      {sourceCommitted.join(" ")}
                      {sourceDraft && (
                        <span className="caption-draft">
                          {sourceCommitted.length > 0 ? " " : ""}
                          {sourceDraft}
                        </span>
                      )}
                    </>
                  )}
                </p>
              </div>

              <hr className="caption-divider" />

              <div className="target-columns">
                {displayTargets.map((lang) => {
                  const committed = translationsCommitted[lang] ?? [];
                  const draft = translationsDraft[lang] ?? "";
                  return (
                    <div key={lang} className="caption-block">
                      <span className="caption-label accent">
                        TRANSLATION ({lang.toUpperCase()})
                      </span>
                      <p
                        className={`caption-translation ${
                          committed.length === 0 && !draft ? "muted" : ""
                        }`}
                      >
                        {committed.length === 0 && !draft ? (
                          "Live translated captions and translated speech output will appear here."
                        ) : (
                          <>
                            {committed.join(" ")}
                            {draft && (
                              <span className="caption-draft">
                                {committed.length > 0 ? " " : ""}
                                {draft}
                              </span>
                            )}
                          </>
                        )}
                      </p>
                    </div>
                  );
                })}
              </div>
            </section>

            {/* Luna Action Footer */}
            <footer className="action-footer">
              <div className="row-center">
                {!isBusy ? (
                  <>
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
                      <>
                        <button
                          type="button"
                          className="primary-btn"
                          onClick={() => void handleStartMicSession()}
                        >
                          Start Microphone
                        </button>
                        <button
                          type="button"
                          className="ghost-btn"
                          onClick={() => wavInputRef.current?.click()}
                        >
                          Stream 16 kHz WAV File
                        </button>
                        <input
                          ref={wavInputRef}
                          type="file"
                          accept=".wav,audio/wav"
                          style={{ display: "none" }}
                          onChange={(e) => void handleWavFileSelected(e)}
                        />
                      </>
                    )}
                  </>
                ) : (
                  <>
                    <button
                      type="button"
                      className="danger-btn"
                      disabled={sessionState === "draining"}
                      onClick={() => void handleStopSession()}
                    >
                      {sessionState === "draining" ? "Draining Final Words…" : "Stop Interpreting"}
                    </button>
                    <button
                      type="button"
                      className="ghost-btn"
                      onClick={() => void handleCancelSession()}
                    >
                      Cancel
                    </button>
                  </>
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
