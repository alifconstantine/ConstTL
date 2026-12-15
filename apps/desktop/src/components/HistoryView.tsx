import { useEffect, useRef, useState } from "react";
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

  async function handleRename() {
    if (!detail) return;
    const next = window.prompt("Rename session", detail.summary.title);
    if (!next || !next.trim()) return;
    await renameHistory(detail.summary.id, next.trim());
    await refresh();
    await openDetail(detail.summary.id);
  }

  async function handleDelete(id: string) {
    await deleteHistory(id);
    if (detail?.summary.id === id) setDetail(null);
    await refresh();
  }

  return (
    <div className="history-layout">
      <section className="luna-card history-list-panel">
        <div className="section-head">
          <h2>Saved Sessions (SQLite + FTS5)</h2>
          <input
            type="search"
            className="search-input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search captions (FTS5 keyword search)…"
          />
        </div>

        {query.trim() ? (
          <div className="list-stack">
            {hits.length === 0 ? (
              <p className="muted">No matching segments found for &ldquo;{query}&rdquo;.</p>
            ) : (
              hits.map((hit) => (
                <button
                  key={hit.segmentId}
                  type="button"
                  className="history-row"
                  onClick={() => void openDetail(hit.sessionId, hit.startMs)}
                >
                  <div className="row-between">
                    <strong>{hit.sessionTitle}</strong>
                    <span className="mono">{formatDuration(hit.startMs)}</span>
                  </div>
                  <p className="muted">{hit.sourceText}</p>
                  <p className="accent-text">{hit.translationText}</p>
                </button>
              ))
            )}
          </div>
        ) : (
          <div className="list-stack">
            {sessions.length === 0 ? (
              <div className="empty-box">
                <p>No saved interpreting sessions yet.</p>
                <p className="muted">
                  Completed interpreting sessions are automatically archived to SQLite with full-text
                  search, WAV audio replay, and 1-click SRT / WebVTT / TXT export.
                </p>
              </div>
            ) : (
              sessions.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  className={`history-row ${detail?.summary.id === s.id ? "selected" : ""}`}
                  onClick={() => void openDetail(s.id)}
                >
                  <div className="row-between">
                    <strong>{s.title}</strong>
                    <span className="mono">{formatDuration(s.durationMs)}</span>
                  </div>
                  <div className="row-between meta-line">
                    <span>
                      {s.sourceLanguage.toUpperCase()} → {s.targetLanguages.join(", ").toUpperCase()} ·{" "}
                      {s.providerId}
                    </span>
                    <span>{s.segmentCount} segments</span>
                  </div>
                </button>
              ))
            )}
          </div>
        )}
      </section>

      <section className="luna-card history-detail-panel">
        {detail ? (
          <>
            <div className="row-between">
              <div>
                <h2>{detail.summary.title}</h2>
                <p className="muted">
                  {detail.summary.sourceLanguage.toUpperCase()} →{" "}
                  {detail.summary.targetLanguages.join(", ").toUpperCase()} ·{" "}
                  {formatDuration(detail.summary.durationMs)}
                </p>
              </div>
              <div className="row-center">
                <button type="button" className="ghost-btn" onClick={() => void handleRename()}>
                  Rename
                </button>
                <button
                  type="button"
                  className="ghost-btn danger"
                  onClick={() => void handleDelete(detail.summary.id)}
                >
                  Delete
                </button>
              </div>
            </div>

            {/* Archived WAV Audio Replay Bar with Click-to-Seek */}
            <div className="audio-replay-bar">
              <select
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
                    Translated Speech (output-{lang}.wav)
                  </option>
                ))}
              </select>
              {audioUrl ? (
                <audio ref={audioRef} controls src={audioUrl} className="audio-el" />
              ) : (
                <span className="meta-line">No archived WAV track available for this selection.</span>
              )}
            </div>

            <div className="export-bar">
              <select
                value={trackMode}
                onChange={(e) => setTrackMode(e.target.value as SubtitleTrackMode)}
              >
                <option value="bilingual">Bilingual (Source + Translation)</option>
                <option value="target_only">Translation Only</option>
                <option value="source_only">Source Only</option>
              </select>
              <button type="button" className="ghost-btn" onClick={() => void handleExport("srt")}>
                Export .SRT
              </button>
              <button type="button" className="ghost-btn" onClick={() => void handleExport("vtt")}>
                Export .VTT
              </button>
              <button type="button" className="ghost-btn" onClick={() => void handleExport("txt")}>
                Export .TXT
              </button>
            </div>

            {status && <p className="notice">{status}</p>}

            <div className="transcript-list">
              {detail.segments.map((seg) => (
                <button
                  key={seg.id}
                  type="button"
                  className={`segment-item clickable ${activeSegId === seg.id ? "selected" : ""}`}
                  onClick={() => seekTo(seg.startMs, seg.id)}
                  title="Click to seek archived audio to this timestamp"
                >
                  <span className="mono muted">{formatDuration(seg.startMs)}</span>
                  <div>
                    <p className="muted">{seg.sourceText}</p>
                    <p className="translation-line">{seg.translationText}</p>
                  </div>
                </button>
              ))}
            </div>
          </>
        ) : (
          <div className="empty-box">
            <p>Select a session to replay archived audio, click timestamps to seek, or export subtitles.</p>
          </div>
        )}
      </section>
    </div>
  );
}
