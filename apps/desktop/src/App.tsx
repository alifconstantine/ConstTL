import { useEffect, useRef, useState, type ChangeEvent } from "react";
import {
  AlertCircle,
  AlertTriangle,
  ArrowLeftRight,
  ArrowRight,
  Clock,
  FileAudio,
  HardDriveDownload,
  KeyRound,
  Mic,
  Moon,
  PanelLeft,
  PanelLeftClose,
  SlidersHorizontal,
  Square,
  Sun,
  Volume2,
  VolumeX,
} from "lucide-react";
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
import { ConstTlLogo } from "./components/ConstTlLogo";
import { HistoryView } from "./components/HistoryView";
import { ProviderLogo } from "./components/ProviderLogo";
import { ScrollArea } from "./components/ScrollArea";
import { SettingsView } from "./components/SettingsView";
import { PcmStreamPlayer } from "./lib/pcmPlayer";

type StudioView = "live" | "conversation" | "history" | "providers" | "models";
type ConversationSide = "side_a" | "side_b";

const CAPTURE_SOURCES: { id: Exclude<TranslationMode, "conversation">; label: string }[] = [
  { id: "voice", label: "Microphone" },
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

const VIEW_TITLES: Record<StudioView, string> = {
  live: "Live Interpreting",
  conversation: "Face-to-Face",
  history: "History",
  providers: "Providers & Keys",
  models: "Local Models",
};

export function App() {
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [view, setView] = useState<StudioView>("live");
  const [bootstrap, setBootstrap] = useState<WorkspaceBootstrap | null>(null);
  const [audioDevices, setAudioDevices] = useState<AudioDeviceInfo[]>([]);
  const [selectedMicId, setSelectedMicId] = useState<string>("");
  const [selectedProviderId, setSelectedProviderId] = useState<string>("gemini");
  const [settingsFocusProvider, setSettingsFocusProvider] = useState<string | undefined>(undefined);
  const [soloMode, setSoloMode] = useState<Exclude<TranslationMode, "conversation">>("voice");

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

  const activeMode: TranslationMode = view === "conversation" ? "conversation" : soloMode;

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    playerRef.current?.setMuted(muted);
  }, [muted]);

  useEffect(() => {
    playerRef.current?.setPlaybackRate(ttsRate);
  }, [ttsRate]);

  // Keyboard shortcuts: M toggles audio mute, Space switches turn in Face-to-Face
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      const target = e.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      if (e.key.toLowerCase() === "m" && !e.ctrlKey && !e.metaKey && !e.altKey) {
        setMuted((prev) => !prev);
      }
      if (e.code === "Space" && view === "conversation") {
        e.preventDefault();
        setActiveSide((prev) => (prev === "side_a" ? "side_b" : "side_a"));
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [view]);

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
    if (activeMode === "conversation") {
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
        mode: activeMode,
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
        mode: activeMode,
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
        <ConstTlLogo size={28} showWordmark={false} />
        <span>Loading constTL…</span>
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
  const isLiveSurface = view === "live" || view === "conversation";
  const hasTranscript =
    sourceCommitted.length > 0 ||
    sourceDraft.length > 0 ||
    displayTargets.some(
      (lang) =>
        (translationsCommitted[lang]?.length ?? 0) > 0 ||
        (translationsDraft[lang]?.length ?? 0) > 0
    );

  return (
    <div className="studio-shell">
      {/* Left Studio Sidebar (224px, Const Harness geometry) */}
      <aside className={`studio-sidebar ${sidebarOpen ? "" : "collapsed"}`} aria-label="Workspace">
        <div className="sidebar-top">
          <ConstTlLogo size={22} />
          <button
            type="button"
            className="icon-btn"
            onClick={() => setSidebarOpen(false)}
            title="Collapse sidebar"
            aria-label="Collapse sidebar"
          >
            <PanelLeftClose size={16} strokeWidth={1.75} />
          </button>
        </div>

        <ScrollArea className="sidebar-nav-scroll">
          <nav className="sidebar-nav-group" aria-label="Primary navigation">
            <span className="sidebar-section-label">Interpret</span>
            <button
              type="button"
              className={`nav-item ${view === "live" ? "active" : ""}`}
              onClick={() => setView("live")}
            >
              <Mic size={15} strokeWidth={1.75} className="nav-item-icon" />
              <span>Live Interpreting</span>
              {isBusy && activeMode !== "conversation" && <span className="nav-item-badge live" />}
            </button>
            <button
              type="button"
              className={`nav-item ${view === "conversation" ? "active" : ""}`}
              onClick={() => setView("conversation")}
            >
              <ArrowLeftRight size={15} strokeWidth={1.75} className="nav-item-icon" />
              <span>Face-to-Face</span>
              {isBusy && activeMode === "conversation" && <span className="nav-item-badge live" />}
            </button>

            <span className="sidebar-section-label">Workspace</span>
            <button
              type="button"
              className={`nav-item ${view === "history" ? "active" : ""}`}
              onClick={() => setView("history")}
            >
              <Clock size={15} strokeWidth={1.75} className="nav-item-icon" />
              <span>History</span>
            </button>
            <button
              type="button"
              className={`nav-item ${view === "providers" ? "active" : ""}`}
              onClick={() => setView("providers")}
            >
              <SlidersHorizontal size={15} strokeWidth={1.75} className="nav-item-icon" />
              <span>Providers &amp; Keys</span>
            </button>
            <button
              type="button"
              className={`nav-item ${view === "models" ? "active" : ""}`}
              onClick={() => setView("models")}
            >
              <HardDriveDownload size={15} strokeWidth={1.75} className="nav-item-icon" />
              <span>Local Models</span>
            </button>
          </nav>
        </ScrollArea>

        <div className="sidebar-footer">
          {activeProvider && (
            <button
              type="button"
              className="sidebar-engine-btn"
              onClick={() => {
                setSettingsFocusProvider(activeProvider.id);
                setView("providers");
              }}
              title="Manage active provider"
            >
              <ProviderLogo brandIcon={activeProvider.brandIcon} size={16} />
              <span className="sidebar-engine-meta">
                <span className="sidebar-engine-name">{activeProvider.displayName}</span>
                <span className="sidebar-engine-status">
                  {activeProvider.configured ? "Keychain ready" : "API key needed"}
                </span>
              </span>
              <span className={`status-dot ${activeProvider.configured ? "ready" : ""}`} />
            </button>
          )}

          <div className="sidebar-utility-row">
            <button
              type="button"
              className={`utility-btn ${muted ? "muted-active" : ""}`}
              onClick={() => setMuted((m) => !m)}
              title="Toggle translated speech audio (M)"
            >
              {muted ? <VolumeX size={14} strokeWidth={1.75} /> : <Volume2 size={14} strokeWidth={1.75} />}
              <span>{muted ? "Muted" : "Audio"}</span>
            </button>
            <button
              type="button"
              className="utility-btn"
              onClick={() => setTheme((prev) => (prev === "dark" ? "light" : "dark"))}
              title="Switch appearance"
            >
              {theme === "dark" ? <Sun size={14} strokeWidth={1.75} /> : <Moon size={14} strokeWidth={1.75} />}
              <span>{theme === "dark" ? "Light" : "Dark"}</span>
            </button>
          </div>
        </div>
      </aside>

      {/* Main Studio Canvas (#161616 Dark / #f8f8f8 Light) */}
      <main className="studio-main">
        {/* Seamless borderless top toolbar (zero border-b) */}
        <header className="studio-topbar">
          <div className="topbar-left">
            {!sidebarOpen && (
              <button
                type="button"
                className="icon-btn"
                onClick={() => setSidebarOpen(true)}
                title="Expand sidebar"
                aria-label="Expand sidebar"
              >
                <PanelLeft size={16} strokeWidth={1.75} />
              </button>
            )}
            <h1 className="topbar-title">{VIEW_TITLES[view]}</h1>
            {sessionState !== "idle" && (
              <span
                className={`status-pill ${
                  sessionState === "running"
                    ? "live"
                    : sessionState === "connecting" || sessionState === "draining"
                      ? "connecting"
                      : ""
                }`}
              >
                <span
                  className={`status-dot ${
                    sessionState === "running"
                      ? "live"
                      : sessionState === "connecting" || sessionState === "draining"
                        ? "accent"
                        : ""
                  }`}
                />
                {sessionState === "running"
                  ? "Live"
                  : sessionState === "connecting"
                    ? "Connecting"
                    : sessionState === "draining"
                      ? "Finishing"
                      : sessionState}
              </span>
            )}
          </div>

          {isLiveSurface && (
            <div className="topbar-right">
              {/* Active Provider Chip */}
              <div className="toolbar-chip">
                {activeProvider && <ProviderLogo brandIcon={activeProvider.brandIcon} size={14} />}
                <select
                  aria-label="Provider"
                  className="toolbar-select"
                  value={selectedProviderId}
                  disabled={isBusy}
                  onChange={(e) => setSelectedProviderId(e.target.value)}
                >
                  {byokProviders.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.displayName} {p.configured ? "" : "(Set key)"}
                    </option>
                  ))}
                </select>
              </div>

              {/* Input Source Chip (Solo view) */}
              {view === "live" && (
                <div className="toolbar-chip">
                  <select
                    aria-label="Capture source"
                    className="toolbar-select"
                    value={soloMode}
                    disabled={isBusy}
                    onChange={(e) =>
                      setSoloMode(e.target.value as Exclude<TranslationMode, "conversation">)
                    }
                  >
                    {CAPTURE_SOURCES.map((s) => (
                      <option key={s.id} value={s.id}>
                        {s.label}
                      </option>
                    ))}
                  </select>
                </div>
              )}

              {/* Microphone Device Chip */}
              <div className="toolbar-chip">
                <Mic size={13} strokeWidth={1.75} />
                <select
                  aria-label="Microphone device"
                  className="toolbar-select"
                  value={selectedMicId}
                  disabled={isBusy}
                  onChange={(e) => setSelectedMicId(e.target.value)}
                >
                  <option value="">Default Mic</option>
                  {microphones.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>
          )}
        </header>

        {/* Live & Face-to-Face Workbench */}
        {isLiveSurface && (
          <div className="live-stage">
            <ScrollArea className="live-scroll">
              <div className={`live-reading-column ${!hasTranscript && !isBusy ? "centered-empty" : ""}`}>
                {!hasTranscript && !isBusy ? (
                  <div className="studio-empty">
                    <div className="studio-squircle" aria-hidden="true">
                      {view === "conversation" ? (
                        <ArrowLeftRight size={22} strokeWidth={1.6} />
                      ) : (
                        <Mic size={22} strokeWidth={1.6} />
                      )}
                    </div>
                    <h2>
                      {activeProvider?.configured
                        ? view === "conversation"
                          ? "Ready for Face-to-Face"
                          : "Ready to interpret"
                        : `Connect ${activeProvider?.displayName ?? "a provider"}`}
                    </h2>
                    <p>
                      {activeProvider?.configured
                        ? view === "conversation"
                          ? "Press Start to begin live two-way interpreting. Tap Space anytime to switch the active speaker turn."
                          : `Using ${activeProvider.displayName}. Start your microphone or stream a 16 kHz PCM16 WAV file.`
                        : `Add your ${activeProvider?.displayName ?? "provider"} API key in OS Keychain to start simultaneous speech interpreting.`}
                    </p>
                  </div>
                ) : (
                  <div className="transcript-stack">
                    {/* Source Utterance Surface */}
                    <section className="source-panel" aria-label="Source transcript">
                      <div className="caption-meta-row">
                        <span className="caption-tag">
                          {view === "conversation"
                            ? activeSide === "side_a"
                              ? `Speaker A · ${langA.toUpperCase()}`
                              : `Speaker B · ${langB.toUpperCase()}`
                            : sourceLang === "auto"
                              ? "Original · Auto-LID"
                              : `Original · ${sourceLang.toUpperCase()}`}
                        </span>
                        {audioChunksCount > 0 && (
                          <span className="caption-stat">
                            {audioChunksCount} audio chunks{muted ? " · muted" : ""}
                          </span>
                        )}
                      </div>
                      <p className="source-text">
                        {sourceCommitted.length === 0 && !sourceDraft ? (
                          <span className="draft-span">Listening for speech…</span>
                        ) : (
                          <>
                            {sourceCommitted.join(" ")}
                            {sourceDraft && (
                              <span className="draft-span">
                                {sourceCommitted.length > 0 ? " " : ""}
                                {sourceDraft}
                              </span>
                            )}
                          </>
                        )}
                      </p>
                    </section>

                    {/* Target Translation Columns (Crisp #ffffff Reading Text) */}
                    <div className="target-grid">
                      {displayTargets.map((lang) => {
                        const committed = translationsCommitted[lang] ?? [];
                        const draft = translationsDraft[lang] ?? "";
                        const isEmpty = committed.length === 0 && !draft;
                        const langMeta = bootstrap.languages.find((l) => l.code === lang);
                        return (
                          <section
                            key={lang}
                            className="translation-panel"
                            aria-label={`Translation ${lang}`}
                          >
                            <div className="caption-meta-row">
                              <span className="caption-tag target">
                                {langMeta ? `${langMeta.name} (${lang.toUpperCase()})` : lang.toUpperCase()}
                              </span>
                            </div>
                            <p className={`translation-text ${isEmpty ? "placeholder" : ""}`}>
                              {isEmpty ? (
                                "Live translated captions will stream here…"
                              ) : (
                                <>
                                  {committed.join(" ")}
                                  {draft && (
                                    <span className="draft-span">
                                      {committed.length > 0 ? " " : ""}
                                      {draft}
                                    </span>
                                  )}
                                </>
                              )}
                            </p>
                          </section>
                        );
                      })}
                    </div>
                  </div>
                )}
              </div>
            </ScrollArea>

            {micSilenceWarning && (
              <div className="inline-alert warn" role="status">
                <AlertTriangle size={15} strokeWidth={1.75} />
                <span>
                  No microphone input detected for 5 seconds — verify your input device or hardware mute switch.
                </span>
              </div>
            )}

            {liveError && (
              <div className="inline-alert error" role="alert">
                <AlertCircle size={15} strokeWidth={1.75} />
                <span>{liveError}</span>
              </div>
            )}

            {/* Anchored Bottom Composer Dock (Const Harness Prompt Composer Geometry) */}
            <div className="dock-wrapper">
              <div className="composer-dock">
                {/* Language & Turn Configuration Row */}
                <div className="dock-row">
                  {view === "conversation" ? (
                    <div className="dock-lang-strip">
                      <select
                        aria-label="Speaker A language"
                        className="dock-select"
                        value={langA}
                        disabled={isBusy}
                        onChange={(e) => setLangA(e.target.value)}
                      >
                        {bootstrap.languages.map((l) => (
                          <option key={l.code} value={l.code}>
                            A: {l.name} ({l.nativeName})
                          </option>
                        ))}
                      </select>

                      <button
                        type="button"
                        className="turn-pill"
                        onClick={() => void handleSwitchTurn()}
                        title="Switch active speaker turn (Space)"
                      >
                        <ArrowLeftRight size={13} strokeWidth={1.75} />
                        <span>
                          {activeSide === "side_a"
                            ? `${langA.toUpperCase()} to ${langB.toUpperCase()}`
                            : `${langB.toUpperCase()} to ${langA.toUpperCase()}`}
                        </span>
                        <span className="kbd-hint">Space</span>
                      </button>

                      <select
                        aria-label="Speaker B language"
                        className="dock-select"
                        value={langB}
                        disabled={isBusy}
                        onChange={(e) => setLangB(e.target.value)}
                      >
                        {bootstrap.languages.map((l) => (
                          <option key={l.code} value={l.code}>
                            B: {l.name} ({l.nativeName})
                          </option>
                        ))}
                      </select>
                    </div>
                  ) : (
                    <div className="dock-lang-strip">
                      <select
                        aria-label="Source language"
                        className="dock-select"
                        value={sourceLang}
                        disabled={isBusy}
                        onChange={(e) => setSourceLang(e.target.value)}
                      >
                        <option value="auto">Auto Detect</option>
                        {bootstrap.languages.map((l) => (
                          <option key={l.code} value={l.code}>
                            {l.name}
                          </option>
                        ))}
                      </select>

                      <ArrowRight size={14} strokeWidth={1.75} style={{ color: "var(--text-muted)" }} />

                      <div className="lang-pill-group" role="group" aria-label="Target languages">
                        {bootstrap.languages.slice(0, 8).map((l) => (
                          <button
                            key={l.code}
                            type="button"
                            disabled={isBusy}
                            aria-pressed={targetLangs.includes(l.code)}
                            className={`lang-pill ${targetLangs.includes(l.code) ? "selected" : ""}`}
                            onClick={() => toggleTargetLang(l.code)}
                          >
                            {l.name}
                          </button>
                        ))}
                      </div>
                    </div>
                  )}
                </div>

                {/* Live Mic Level Bar */}
                {isBusy && (
                  <div className="mic-meter" aria-label="Microphone input level">
                    <div
                      className="mic-meter-bar"
                      style={{ width: `${Math.min(100, Math.round(micLevel * 100))}%` }}
                    />
                  </div>
                )}

                {/* Bottom Action Strip */}
                <div className="dock-row">
                  <div className="dock-actions-left">
                    {!isBusy && activeProvider?.configured && (
                      <>
                        <button
                          type="button"
                          className="const-btn-secondary sm"
                          onClick={() => wavInputRef.current?.click()}
                        >
                          <FileAudio size={14} strokeWidth={1.75} />
                          <span>Stream WAV</span>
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

                    <div className="rate-group" role="group" aria-label="TTS playback speed">
                      {TTS_RATES.map((r) => (
                        <button
                          key={r}
                          type="button"
                          aria-pressed={ttsRate === r}
                          className={`rate-btn ${ttsRate === r ? "active" : ""}`}
                          onClick={() => setTtsRate(r)}
                        >
                          {r}x
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="dock-actions-right">
                    {!isBusy ? (
                      activeProvider && !activeProvider.configured ? (
                        <button
                          type="button"
                          className="const-btn-primary"
                          onClick={() => {
                            setSettingsFocusProvider(activeProvider.id);
                            setView("providers");
                          }}
                        >
                          <KeyRound size={14} strokeWidth={1.75} />
                          <span>Configure {activeProvider.displayName}</span>
                        </button>
                      ) : (
                        <button
                          type="button"
                          className="const-btn-primary"
                          onClick={() => void handleStartMicSession()}
                        >
                          <Mic size={14} strokeWidth={1.75} />
                          <span>Start Microphone</span>
                        </button>
                      )
                    ) : (
                      <>
                        <button
                          type="button"
                          className="const-btn-secondary"
                          onClick={() => void handleCancelSession()}
                        >
                          Cancel
                        </button>
                        <button
                          type="button"
                          className="const-btn-danger"
                          disabled={sessionState === "draining"}
                          onClick={() => void handleStopSession()}
                        >
                          <Square size={12} fill="currentColor" strokeWidth={0} />
                          <span>{sessionState === "draining" ? "Finishing…" : "Stop"}</span>
                        </button>
                      </>
                    )}
                  </div>
                </div>
              </div>
            </div>
          </div>
        )}

        {view === "history" && <HistoryView />}

        {(view === "providers" || view === "models") && (
          <SettingsView
            section={view}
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
