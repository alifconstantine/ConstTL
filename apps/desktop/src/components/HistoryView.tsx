import { useEffect, useRef, useState } from "react";
import { Check, Clock, Download, Pencil, Search, Trash2, Volume2, X } from "lucide-react";
import type {
  HistorySearchHit,
  HistorySessionDetail,
  HistorySessionSummary,
  SubtitleFormat,
  SubtitleTrackMode,
} from "@consttl/ui/types";
import {
  deleteHistory,
  exportHistorySubtitles,
  getHistoryDetail,
  listHistory,
  readSessionAudioBase64,
  renameHistory,
  searchHistory,
} from "../api";
import { ScrollArea } from "./ScrollArea";

function formatDuration(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

function downloadText(content: string, filename: string, mimeType: string) {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

function base64WavToObjectUrl(b64: string): string {
  const binary = atob(b64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return URL.createObjectURL(new Blob([bytes], { type: "audio/wav" }));
}

export function HistoryView() {
  const [sessions, setSessions] = useState<HistorySessionSummary[]>([]);
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<HistorySearchHit[]>([]);
  const [detail, setDetail] = useState<HistorySessionDetail | null>(null);
  const [trackMode, setTrackMode] = useState<SubtitleTrackMode>("bilingual");
  const [audioKind, setAudioKind] = useState<string>("input");
  const [audioUrl, setAudioUrl] = useState<string | null>(null);
  const [activeSegId, setActiveSegId] = useState<string | null>(null);
  const [renaming, setRenaming] = useState(false);
  const [renameDraft, setRenameDraft] = useState("");
  const [status, setStatus] = useState<string | null>(null);

  const audioRef = useRef<HTMLAudioElement | null>(null);

  async function refresh() {
    try {
      const list = await listHistory(50);
      setSessions(list);
    } catch (err) {
      setStatus(`Failed to load history: ${err instanceof Error ? err.message : String(err)}`);
    }
  }

  useEffect(() => {
    void refresh();
  }, []);

  useEffect(() => {
    return () => {
      if (audioUrl) URL.revokeObjectURL(audioUrl);
    };
  }, [audioUrl]);

  useEffect(() => {
    const trimmed = query.trim();
    if (!trimmed) {
      setHits([]);
      return;
    }
    const timer = setTimeout(() => {
      void searchHistory(trimmed, 30)
        .then(setHits)
        .catch(() => setHits([]));
    }, 180);
    return () => clearTimeout(timer);
  }, [query]);

  async function loadAudioTrack(sessionId: string, kind: string) {
    if (audioUrl) {
      URL.revokeObjectURL(audioUrl);
      setAudioUrl(null);
    }
    try {
      const b64 = await readSessionAudioBase64(sessionId, kind);
      if (b64) {
        setAudioUrl(base64WavToObjectUrl(b64));
      }
    } catch {
      setAudioUrl(null);
    }
  }

  async function openDetail(sessionId: string, seekMs?: number) {
    try {
      const loaded = await getHistoryDetail(sessionId);
      setDetail(loaded);
      setRenaming(false);
      setRenameDraft(loaded.summary.title);
      setAudioKind("input");
      setStatus(null);
      await loadAudioTrack(sessionId, "input");
      if (typeof seekMs === "number") {
        setTimeout(() => seekTo(seekMs), 120);
      }
    } catch (err) {
      setStatus(`Could not load session: ${err instanceof Error ? err.message : String(err)}`);
    }
  }

  function seekTo(startMs: number, segId?: string) {
    if (segId) setActiveSegId(segId);
    const el = audioRef.current;
    if (!el || !audioUrl) return;
    el.currentTime = Math.max(0, startMs / 1000);
    void el.play().catch(() => {});
  }

  async function handleExport(format: SubtitleFormat) {
    if (!detail) return;
    try {
      const res = await exportHistorySubtitles(detail.summary.id, format, trackMode);
      downloadText(res.content, res.filename, res.mimeType);
      setStatus(`Exported ${res.filename}`);
    } catch (err) {
      setStatus(`Export failed: ${err instanceof Error ? err.message : String(err)}`);
    }
  }

  async function handleRenameSubmit() {
    if (!detail) return;
    const trimmed = renameDraft.trim();
    if (!trimmed) return;
    await renameHistory(detail.summary.id, trimmed);
    setRenaming(false);
    await refresh();
    await openDetail(detail.summary.id);
  }

  async function handleDelete(id: string) {
    await deleteHistory(id);
    if (detail?.summary.id === id) setDetail(null);
    await refresh();
  }

  return (
    <div className="split-stage">
      {/* Left Session List */}
      <section className="split-list-panel" aria-label="Saved sessions">
        <div className="search-box">
          <Search size={14} strokeWidth={1.75} className="search-box-icon" />
          <input
            type="search"
            className="const-input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search captions…"
            aria-label="Search saved captions"
          />
        </div>

        <ScrollArea className="list-scroll">
          {query.trim() ? (
            <div className="list-items">
              {hits.length === 0 ? (
                <div className="studio-empty">
                  <p>No matching captions for &ldquo;{query}&rdquo;.</p>
                </div>
              ) : (
                hits.map((hit) => (
                  <button
                    key={hit.segmentId}
                    type="button"
                    className="list-row"
                    onClick={() => void openDetail(hit.sessionId, hit.startMs)}
                  >
                    <div className="list-row-top">
                      <span className="list-row-title">{hit.sessionTitle}</span>
                      <span className="list-row-time">{formatDuration(hit.startMs)}</span>
                    </div>
                    <p className="list-row-excerpt">{hit.sourceText}</p>
                    <p className="list-row-translation">{hit.translationText}</p>
                  </button>
                ))
              )}
            </div>
          ) : (
            <div className="list-items">
              {sessions.length === 0 ? (
                <div className="studio-empty">
                  <div className="studio-squircle" aria-hidden="true">
                    <Clock size={20} strokeWidth={1.6} />
                  </div>
                  <h2>No saved sessions</h2>
                  <p>
                    Completed interpreting sessions are archived automatically with WAV audio replay
                    and subtitle export.
                  </p>
                </div>
              ) : (
                sessions.map((s) => (
                  <button
                    key={s.id}
                    type="button"
                    className={`list-row ${detail?.summary.id === s.id ? "selected" : ""}`}
                    onClick={() => void openDetail(s.id)}
                  >
                    <div className="list-row-top">
                      <span className="list-row-title">{s.title}</span>
                      <span className="list-row-time">{formatDuration(s.durationMs)}</span>
                    </div>
                    <div className="list-row-meta">
                      <span>
                        {s.sourceLanguage.toUpperCase()} / {s.targetLanguages.join(", ").toUpperCase()}
                      </span>
                      <span>{s.segmentCount} lines</span>
                    </div>
                  </button>
                ))
              )}
            </div>
          )}
        </ScrollArea>
      </section>

      {/* Right Detail Workbench */}
      <section className="split-detail-panel" aria-label="Session transcript detail">
        {detail ? (
          <ScrollArea className="split-detail-scroll">
            <div className="split-detail-inner">
              <div className="detail-header">
                {renaming ? (
                  <div className="inline-rename-form">
                    <input
                      type="text"
                      className="const-input"
                      value={renameDraft}
                      onChange={(e) => setRenameDraft(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") void handleRenameSubmit();
                        if (e.key === "Escape") setRenaming(false);
                      }}
                      autoFocus
                    />
                    <button
                      type="button"
                      className="icon-btn"
                      onClick={() => void handleRenameSubmit()}
                      aria-label="Save title"
                    >
                      <Check size={15} strokeWidth={1.75} />
                    </button>
                    <button
                      type="button"
                      className="icon-btn"
                      onClick={() => setRenaming(false)}
                      aria-label="Cancel rename"
                    >
                      <X size={15} strokeWidth={1.75} />
                    </button>
                  </div>
                ) : (
                  <div>
                    <h2 className="detail-title">{detail.summary.title}</h2>
                    <p className="detail-subtitle">
                      {detail.summary.sourceLanguage.toUpperCase()} to{" "}
                      {detail.summary.targetLanguages.join(", ").toUpperCase()} ·{" "}
                      {formatDuration(detail.summary.durationMs)} · {detail.summary.providerId}
                    </p>
                  </div>
                )}

                {!renaming && (
                  <div className="dock-actions-right">
                    <button
                      type="button"
                      className="icon-btn"
                      onClick={() => {
                        setRenameDraft(detail.summary.title);
                        setRenaming(true);
                      }}
                      title="Rename session"
                      aria-label="Rename session"
                    >
                      <Pencil size={15} strokeWidth={1.75} />
                    </button>
                    <button
                      type="button"
                      className="icon-btn danger"
                      onClick={() => void handleDelete(detail.summary.id)}
                      title="Delete session"
                      aria-label="Delete session"
                    >
                      <Trash2 size={15} strokeWidth={1.75} />
                    </button>
                  </div>
                )}
              </div>

              {/* WAV Audio Replay Strip */}
              <div className="replay-strip">
                <Volume2 size={15} strokeWidth={1.75} style={{ color: "var(--text-muted)" }} />
                <select
                  aria-label="Archived audio track"
                  className="dock-select"
                  value={audioKind}
                  onChange={(e) => {
                    const next = e.target.value;
                    setAudioKind(next);
                    void loadAudioTrack(detail.summary.id, next);
                  }}
                >
                  <option value="input">Original Input (input.wav)</option>
                  {detail.summary.targetLanguages.map((lang) => (
                    <option key={lang} value={`output-${lang}`}>
                      Translated ({lang.toUpperCase()})
                    </option>
                  ))}
                </select>
                {audioUrl ? (
                  <audio ref={audioRef} controls src={audioUrl} className="replay-audio" />
                ) : (
                  <span className="field-hint">No archived WAV track for this selection.</span>
                )}
              </div>

              {/* Export Bar */}
              <div className="export-strip">
                <select
                  aria-label="Subtitle track mode"
                  className="dock-select"
                  value={trackMode}
                  onChange={(e) => setTrackMode(e.target.value as SubtitleTrackMode)}
                >
                  <option value="bilingual">Bilingual</option>
                  <option value="target_only">Translation Only</option>
                  <option value="source_only">Source Only</option>
                </select>
                <button
                  type="button"
                  className="const-btn-secondary sm"
                  onClick={() => void handleExport("srt")}
                >
                  <Download size={13} strokeWidth={1.75} />
                  <span>SRT</span>
                </button>
                <button
                  type="button"
                  className="const-btn-secondary sm"
                  onClick={() => void handleExport("vtt")}
                >
                  <Download size={13} strokeWidth={1.75} />
                  <span>VTT</span>
                </button>
                <button
                  type="button"
                  className="const-btn-secondary sm"
                  onClick={() => void handleExport("txt")}
                >
                  <Download size={13} strokeWidth={1.75} />
                  <span>TXT</span>
                </button>
              </div>

              {status && <div className="notice-bar">{status}</div>}

              {/* Clickable Timestamp Transcript */}
              <div className="segment-list">
                {detail.segments.map((seg) => (
                  <button
                    key={seg.id}
                    type="button"
                    className={`segment-row ${activeSegId === seg.id ? "selected" : ""}`}
                    onClick={() => seekTo(seg.startMs, seg.id)}
                    title="Jump audio to timestamp"
                  >
                    <span className="segment-ts">{formatDuration(seg.startMs)}</span>
                    <div className="segment-body">
                      <p className="segment-source">{seg.sourceText}</p>
                      <p className="segment-target">{seg.translationText}</p>
                    </div>
                  </button>
                ))}
              </div>
            </div>
          </ScrollArea>
        ) : (
          <div className="live-reading-column centered-empty">
            <div className="studio-empty">
              <div className="studio-squircle" aria-hidden="true">
                <Clock size={22} strokeWidth={1.6} />
              </div>
              <h2>Select a session</h2>
              <p>
                Replay archived audio, click any timestamp to seek, or export bilingual subtitles.
              </p>
            </div>
          </div>
        )}
      </section>
    </div>
  );
}
