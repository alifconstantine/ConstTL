import { useEffect, useState } from "react";
import { Check, Eye, EyeOff, HardDriveDownload, ShieldCheck, Trash2 } from "lucide-react";
import type {
  GlossaryTerm,
  ModelPackSpec,
  ModelPackTier,
  ProviderDescriptor,
  ProviderRole,
} from "@consttl/ui/types";
import { clearProviderKey, saveProviderConfig } from "../api";
import { ProviderLogo } from "./ProviderLogo";
import { ScrollArea } from "./ScrollArea";

interface SettingsViewProps {
  section: "providers" | "models";
  providers: ProviderDescriptor[];
  modelPacks: ModelPackSpec[];
  recommendedPack: ModelPackTier;
  initialProviderId?: string;
  onProviderUpdated: (updated: ProviderDescriptor) => void;
}

const ROLE_LABELS: Record<ProviderRole, string> = {
  realtime_s2st: "Realtime S2ST",
  speech_asr_tts: "ASR & TTS",
  text_translation: "LLM Translate",
  voice_tts_asr: "Voice TTS & ASR",
  custom_compatible: "Custom Endpoint",
  local_embedded: "On-Device Local",
  hybrid_mix: "Hybrid Mix",
};

function parseGlossary(raw: string): GlossaryTerm[] {
  return raw
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const [source, target] = line.split("->").map((s) => s.trim());
      return { source: source ?? "", target: target ?? source ?? "" };
    })
    .filter((item) => item.source.length > 0);
}

function formatGlossary(terms: GlossaryTerm[]): string {
  return terms.map((t) => `${t.source} -> ${t.target}`).join("\n");
}

export function SettingsView({
  section,
  providers,
  modelPacks,
  recommendedPack,
  initialProviderId,
  onProviderUpdated,
}: SettingsViewProps) {
  const byokProviders = providers.filter((p) => p.engine === "byok");
  const [selectedId, setSelectedId] = useState<string>(
    initialProviderId ?? byokProviders[0]?.id ?? "gemini"
  );

  useEffect(() => {
    if (initialProviderId) {
      setSelectedId(initialProviderId);
    }
  }, [initialProviderId]);

  const selected = byokProviders.find((p) => p.id === selectedId) ?? byokProviders[0];

  const [apiKeyInput, setApiKeyInput] = useState("");
  const [showKey, setShowKey] = useState(false);
  const [endpoint, setEndpoint] = useState("");
  const [model, setModel] = useState("");
  const [voice, setVoice] = useState("");
  const [protocol, setProtocol] = useState("openai_realtime");
  const [glossaryRaw, setGlossaryRaw] = useState("");
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<{ text: string; isError?: boolean } | null>(null);

  useEffect(() => {
    if (!selected) return;
    setApiKeyInput("");
    setShowKey(false);
    setEndpoint(selected.settings.endpoint ?? selected.defaultEndpoint);
    setModel(selected.settings.model ?? selected.defaultModel);
    setVoice(selected.settings.voice ?? selected.defaultVoice ?? "");
    setProtocol(selected.settings.protocol ?? "openai_realtime");
    setGlossaryRaw(formatGlossary(selected.settings.glossary ?? []));
    setNotice(null);
  }, [selected?.id]);

  async function handleSave() {
    if (!selected) return;
    setSaving(true);
    setNotice(null);
    try {
      const updated = await saveProviderConfig({
        providerId: selected.id,
        apiKey: apiKeyInput.trim() ? apiKeyInput.trim() : null,
        settings: {
          endpoint: endpoint.trim() || null,
          model: model.trim() || null,
          voice: voice.trim() || null,
          protocol: selected.id === "custom" ? protocol : null,
          glossary: parseGlossary(glossaryRaw),
        },
      });
      onProviderUpdated(updated);
      setApiKeyInput("");
      setNotice({
        text: `Saved ${updated.displayName}. Key stored in OS Keychain.`,
      });
    } catch (err) {
      setNotice({
        text: err instanceof Error ? err.message : String(err),
        isError: true,
      });
    } finally {
      setSaving(false);
    }
  }

  async function handleClearKey() {
    if (!selected) return;
    setSaving(true);
    setNotice(null);
    try {
      const updated = await clearProviderKey(selected.id);
      onProviderUpdated(updated);
      setNotice({ text: `Removed ${updated.displayName} key from OS Keychain.` });
    } catch (err) {
      setNotice({
        text: err instanceof Error ? err.message : String(err),
        isError: true,
      });
    } finally {
      setSaving(false);
    }
  }

  if (section === "models") {
    return (
      <ScrollArea className="models-stage">
        <div className="models-inner">
          <div className="models-intro">
            <h2>Offline Download &amp; Play Packs</h2>
            <p>
              Run simultaneous speech recognition, translation, and voice synthesis 100% locally via
              embedded ONNX &amp; GGML runtimes with resumable downloads and SHA-256 verification.
            </p>
          </div>

          <div className="pack-grid">
            {modelPacks.map((pack) => {
              const isRec = pack.tier === recommendedPack;
              return (
                <article key={pack.id} className={`pack-card ${isRec ? "recommended" : ""}`}>
                  <div className="pack-head">
                    <h3>{pack.name}</h3>
                    {isRec && <span className="rec-pill">Recommended</span>}
                  </div>
                  <p className="pack-summary">{pack.summary}</p>
                  <div className="pack-specs">
                    ~{pack.approxSizeMb} MB · Min {pack.minRamGb} GB RAM
                  </div>
                  <button type="button" className="const-btn-secondary" disabled>
                    <HardDriveDownload size={14} strokeWidth={1.75} />
                    <span>Available in Slice 4</span>
                  </button>
                </article>
              );
            })}
          </div>
        </div>
      </ScrollArea>
    );
  }

  return (
    <div className="split-stage">
      {/* Left BYOK Provider List */}
      <section className="split-list-panel" aria-label="BYOK cloud providers">
        <ScrollArea className="list-scroll">
          <div className="list-items">
            {byokProviders.map((p) => {
              const active = p.id === selected?.id;
              return (
                <button
                  key={p.id}
                  type="button"
                  className={`provider-list-item ${active ? "selected" : ""}`}
                  onClick={() => setSelectedId(p.id)}
                >
                  <span className="provider-icon-box">
                    <ProviderLogo brandIcon={p.brandIcon} size={18} />
                  </span>
                  <span className="provider-list-copy">
                    <span className="provider-list-name">{p.displayName}</span>
                    <span className="provider-list-role">{ROLE_LABELS[p.role]}</span>
                  </span>
                  <span
                    className={`status-dot ${p.configured ? "ready" : ""}`}
                    title={p.configured ? "Configured" : "Not configured"}
                  />
                </button>
              );
            })}
          </div>
        </ScrollArea>
      </section>

      {/* Right Provider Configuration Panel */}
      <section className="split-detail-panel" aria-label="Provider configuration">
        {selected && (
          <ScrollArea className="split-detail-scroll">
            <div className="split-detail-inner">
              <div className="detail-header">
                <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
                  <span className="provider-icon-box lg">
                    <ProviderLogo brandIcon={selected.brandIcon} size={22} />
                  </span>
                  <div>
                    <h2 className="detail-title">{selected.displayName}</h2>
                    <p className="detail-subtitle">{selected.description}</p>
                  </div>
                </div>
                <span className={`status-pill ${selected.configured ? "ready" : ""}`}>
                  {selected.configured ? (
                    <>
                      <ShieldCheck size={12} strokeWidth={1.8} />
                      <span>{selected.maskedKeyPreview ?? "Saved"}</span>
                    </>
                  ) : (
                    <span>Key required</span>
                  )}
                </span>
              </div>

              <div className="settings-fields">
                <div className="field-group full">
                  <label className="field-label" htmlFor="provider-api-key">
                    API Key
                  </label>
                  <div className="password-wrap">
                    <input
                      id="provider-api-key"
                      type={showKey ? "text" : "password"}
                      className="const-input code-value"
                      value={apiKeyInput}
                      onChange={(e) => setApiKeyInput(e.target.value)}
                      placeholder={
                        selected.configured
                          ? `Stored in OS Keychain (${selected.maskedKeyPreview}) — enter new key to replace`
                          : `Enter ${selected.displayName} API key…`
                      }
                      autoComplete="off"
                    />
                    <button
                      type="button"
                      className="icon-btn password-toggle"
                      onClick={() => setShowKey((v) => !v)}
                      aria-label={showKey ? "Hide API key" : "Show API key"}
                    >
                      {showKey ? <EyeOff size={15} strokeWidth={1.75} /> : <Eye size={15} strokeWidth={1.75} />}
                    </button>
                  </div>
                  <p className="field-hint">
                    Stored exclusively in Windows Credential Manager, macOS Keychain, or Linux Secret
                    Service.
                  </p>
                </div>

                <div className="field-group">
                  <label className="field-label" htmlFor="provider-model">
                    Model
                  </label>
                  <input
                    id="provider-model"
                    type="text"
                    className="const-input code-value"
                    value={model}
                    onChange={(e) => setModel(e.target.value)}
                    placeholder={selected.defaultModel}
                  />
                </div>

                <div className="field-group">
                  <label className="field-label" htmlFor="provider-voice">
                    Voice
                  </label>
                  <input
                    id="provider-voice"
                    type="text"
                    className="const-input"
                    value={voice}
                    onChange={(e) => setVoice(e.target.value)}
                    placeholder={selected.defaultVoice ?? "Auto"}
                  />
                </div>

                <div className="field-group full">
                  <label className="field-label" htmlFor="provider-endpoint">
                    Endpoint URL
                  </label>
                  <input
                    id="provider-endpoint"
                    type="text"
                    className="const-input code-value"
                    value={endpoint}
                    onChange={(e) => setEndpoint(e.target.value)}
                    placeholder={selected.defaultEndpoint}
                  />
                </div>

                {selected.id === "custom" && (
                  <div className="field-group full">
                    <label className="field-label" htmlFor="provider-protocol">
                      Protocol
                    </label>
                    <select
                      id="provider-protocol"
                      className="const-select"
                      value={protocol}
                      onChange={(e) => setProtocol(e.target.value)}
                    >
                      <option value="openai_realtime">OpenAI-Compatible Realtime (WSS)</option>
                      <option value="openai_chat">OpenAI-Compatible Chat Completions (HTTPS)</option>
                      <option value="openai_audio">OpenAI-Compatible Audio ASR/TTS (HTTPS)</option>
                    </select>
                  </div>
                )}

                <div className="field-group full">
                  <label className="field-label" htmlFor="provider-glossary">
                    Glossary &amp; Hotwords
                  </label>
                  <textarea
                    id="provider-glossary"
                    rows={3}
                    className="const-textarea"
                    value={glossaryRaw}
                    onChange={(e) => setGlossaryRaw(e.target.value)}
                    placeholder={"constTL -> constTL\nSimultaneous Interpreting -> Penerjemahan Simultan"}
                  />
                  <p className="field-hint">One mapping per line using Source -&gt; Target.</p>
                </div>
              </div>

              {notice && (
                <div className={`notice-bar ${notice.isError ? "error" : ""}`} role="status">
                  {!notice.isError && <Check size={14} strokeWidth={1.8} />}
                  <span>{notice.text}</span>
                </div>
              )}

              <div className="editor-actions">
                <button
                  type="button"
                  className="const-btn-primary"
                  disabled={saving}
                  onClick={() => void handleSave()}
                >
                  {saving ? "Saving…" : `Save ${selected.displayName}`}
                </button>
                {selected.configured && (
                  <button
                    type="button"
                    className="const-btn-ghost-danger"
                    disabled={saving}
                    onClick={() => void handleClearKey()}
                  >
                    <Trash2 size={14} strokeWidth={1.75} />
                    <span>Remove Key</span>
                  </button>
                )}
              </div>
            </div>
          </ScrollArea>
        )}
      </section>
    </div>
  );
}
