import { useEffect, useState } from "react";
import type {
  GlossaryTerm,
  ModelPackSpec,
  ModelPackTier,
  ProviderDescriptor,
  ProviderRole,
} from "@consttl/ui/types";
import { clearProviderKey, saveProviderConfig } from "../api";
import { ProviderLogo } from "./ProviderLogo";

interface SettingsViewProps {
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
  const selected = byokProviders.find((p) => p.id === selectedId) ?? byokProviders[0];

  const [apiKeyInput, setApiKeyInput] = useState("");
  const [endpoint, setEndpoint] = useState("");
  const [model, setModel] = useState("");
  const [voice, setVoice] = useState("");
  const [protocol, setProtocol] = useState("openai_realtime");
  const [glossaryRaw, setGlossaryRaw] = useState("");
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    if (!selected) return;
    setApiKeyInput("");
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
      setNotice(`Saved ${updated.displayName} settings. API key stored securely in OS Keychain.`);
    } catch (err) {
      setNotice(`Error: ${err instanceof Error ? err.message : String(err)}`);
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
      setNotice(`Removed ${updated.displayName} API key from OS Keychain.`);
    } catch (err) {
      setNotice(`Error: ${err instanceof Error ? err.message : String(err)}`);
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="stack-lg">
      <section className="luna-card">
        <div className="section-head">
          <div>
            <h2>BYOK Cloud Providers</h2>
            <p className="muted">
              API keys are stored exclusively in your OS Keychain (Windows Credential Manager /
              macOS Keychain / Linux Secret Service) — never in plaintext files.
            </p>
          </div>
        </div>

        <div className="provider-grid">
          {byokProviders.map((p) => {
            const active = p.id === selected?.id;
            return (
              <button
                key={p.id}
                type="button"
                className={`provider-tile ${active ? "selected" : ""}`}
                onClick={() => setSelectedId(p.id)}
              >
                <div className="provider-tile-top">
                  <span className="logo-frame">
                    <ProviderLogo brandIcon={p.brandIcon} size={20} />
                  </span>
                  <span className={`status-dot ${p.configured ? "ready" : ""}`} />
                </div>
                <div className="provider-tile-name">{p.displayName}</div>
                <div className="provider-tile-meta">
                  <span>{ROLE_LABELS[p.role]}</span>
                  <span>{p.configured ? p.maskedKeyPreview ?? "Configured" : "Not set"}</span>
                </div>
              </button>
            );
          })}
        </div>

        {selected && (
          <div className="provider-editor">
            <div className="editor-header">
              <div className="row-center">
                <span className="logo-frame lg">
                  <ProviderLogo brandIcon={selected.brandIcon} size={22} />
                </span>
                <div>
                  <h3>{selected.displayName}</h3>
                  <p className="muted">{selected.description}</p>
                </div>
              </div>
              <span className={`pill ${selected.configured ? "pill-ready" : ""}`}>
                {selected.configured
                  ? `Key saved (${selected.maskedKeyPreview ?? "••••"})`
                  : "API key required"}
              </span>
            </div>

            <div className="form-grid">
              <label className="field">
                <span>API Key (stored in OS Keychain)</span>
                <input
                  type="password"
                  value={apiKeyInput}
                  onChange={(e) => setApiKeyInput(e.target.value)}
                  placeholder={
                    selected.configured
                      ? `Stored (${selected.maskedKeyPreview}) — enter new key to replace`
                      : `Enter ${selected.displayName} API key…`
                  }
                  autoComplete="off"
                />
              </label>

              <label className="field">
                <span>Model</span>
                <input
                  type="text"
                  value={model}
                  onChange={(e) => setModel(e.target.value)}
                  placeholder={selected.defaultModel}
                />
              </label>

              <label className="field">
                <span>Endpoint URL</span>
                <input
                  type="text"
                  value={endpoint}
                  onChange={(e) => setEndpoint(e.target.value)}
                  placeholder={selected.defaultEndpoint}
                />
              </label>

              <label className="field">
                <span>Voice (optional)</span>
                <input
                  type="text"
                  value={voice}
                  onChange={(e) => setVoice(e.target.value)}
                  placeholder={selected.defaultVoice ?? "Auto / Voice replication"}
                />
              </label>

              {selected.id === "custom" && (
                <label className="field">
                  <span>Protocol</span>
                  <select value={protocol} onChange={(e) => setProtocol(e.target.value)}>
                    <option value="openai_realtime">OpenAI-Compatible Realtime (WSS)</option>
                    <option value="openai_chat">OpenAI-Compatible Chat Completions (HTTPS)</option>
                    <option value="openai_audio">OpenAI-Compatible Audio ASR/TTS (HTTPS)</option>
                  </select>
                </label>
              )}
            </div>

            <label className="field">
              <span>Glossary / Hotwords (one per line: Source -&gt; Target)</span>
              <textarea
                rows={3}
                value={glossaryRaw}
                onChange={(e) => setGlossaryRaw(e.target.value)}
                placeholder={"constTL -> constTL\nSimultaneous Interpreting -> Penerjemahan Simultan"}
              />
            </label>

            {notice && <p className="notice">{notice}</p>}

            <div className="editor-actions">
              <button
                type="button"
                className="primary-btn"
                disabled={saving}
                onClick={() => void handleSave()}
              >
                {saving ? "Saving…" : `Save ${selected.displayName}`}
              </button>
              {selected.configured && (
                <button
                  type="button"
                  className="ghost-btn danger"
                  disabled={saving}
                  onClick={() => void handleClearKey()}
                >
                  Remove Saved Key
                </button>
              )}
            </div>
          </div>
        )}
      </section>

      <section className="luna-card">
        <div className="section-head">
          <div>
            <h2>Local &ldquo;Download &amp; Play&rdquo; Packs (Slice 4)</h2>
            <p className="muted">
              100% offline embedded ONNX/GGML runtime with resumable downloads &amp; SHA-256 verification.
            </p>
          </div>
        </div>
        <div className="pack-grid">
          {modelPacks.map((pack) => {
            const isRec = pack.tier === recommendedPack;
            return (
              <article key={pack.id} className={`pack-card ${isRec ? "recommended" : ""}`}>
                <div className="row-between">
                  <h3>{pack.name}</h3>
                  {isRec && <span className="pill pill-accent">Recommended</span>}
                </div>
                <p className="muted">{pack.summary}</p>
                <p className="meta-line">
                  ~{pack.approxSizeMb} MB · Min {pack.minRamGb} GB RAM
                </p>
                <button type="button" className="ghost-btn" disabled>
                  Download Pack (Coming in Slice 4)
                </button>
              </article>
            );
          })}
        </div>
      </section>
    </div>
  );
}
