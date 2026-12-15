import { useEffect, useState } from "react";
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

export function HistoryView() {
  const [sessions, setSessions] = useState<HistorySessionSummary[]>([]);
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<HistorySearchHit[]>([]);
  const [detail, setDetail] = useState<HistorySessionDetail | null>(null);
  const [trackMode, setTrackMode] = useState<SubtitleTrackMode>("bilingual");
  const [status, setStatus] = useState<string | null>(null);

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

  async function openDetail(sessionId: string) {
    try {
      const loaded = await getHistoryDetail(sessionId);
      setDetail(loaded);
      setStatus(null);
    } catch (err) {
      setStatus(`Could not load session: ${err instanceof Error ? err.message : String(err)}`);
    }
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
                  onClick={() => void openDetail(hit.sessionId)}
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
                  search and 1-click SRT / WebVTT / TXT export.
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
                <article key={seg.id} className="segment-item">
                  <span className="mono muted">{formatDuration(seg.startMs)}</span>
                  <div>
                    <p className="muted">{seg.sourceText}</p>
                    <p className="translation-line">{seg.translationText}</p>
                  </div>
                </article>
              ))}
            </div>
          </>
        ) : (
          <div className="empty-box">
            <p>Select a session to inspect captions, search timestamps, or export subtitles.</p>
          </div>
        )}
      </section>
    </div>
  );
}
