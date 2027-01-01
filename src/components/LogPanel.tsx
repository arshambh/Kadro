import React, { useEffect, useMemo, useRef, useState } from "react";
import { Check, Copy, ScrollText, Trash2, X } from "lucide-react";
import type { LogEntry } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

interface LogPanelProps {
  logs: LogEntry[];
  logFilePath: string;
  t: Translations;
  onClear: () => void;
  onClose: () => void;
}

type LevelFilter = "ALL" | "INFO" | "WARN" | "ERROR";

export const LogPanel: React.FC<LogPanelProps> = ({
  logs,
  logFilePath,
  t,
  onClear,
  onClose,
}) => {
  const [levelFilter, setLevelFilter] = useState<LevelFilter>("ALL");
  const [query, setQuery] = useState("");
  const [autoScroll, setAutoScroll] = useState(true);
  const [copied, setCopied] = useState(false);
  const listRef = useRef<HTMLDivElement | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return logs.filter((entry) => {
      if (levelFilter !== "ALL" && entry.level !== levelFilter) return false;
      if (!q) return true;
      return (
        entry.message.toLowerCase().includes(q) ||
        entry.scope.toLowerCase().includes(q) ||
        (entry.detail?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [logs, levelFilter, query]);

  useEffect(() => {
    if (autoScroll && listRef.current) {
      listRef.current.scrollTop = listRef.current.scrollHeight;
    }
  }, [filtered, autoScroll]);

  const errorCount = useMemo(
    () => logs.filter((l) => l.level === "ERROR").length,
    [logs],
  );
  const warnCount = useMemo(
    () => logs.filter((l) => l.level === "WARN").length,
    [logs],
  );

  const handleCopy = async () => {
    const text = filtered
      .map((l) =>
        l.detail
          ? `[${l.timestamp}] [${l.level}] [${l.scope}] ${l.message} | ${l.detail}`
          : `[${l.timestamp}] [${l.level}] [${l.scope}] ${l.message}`,
      )
      .join("\n");
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // Fallback ignored if clipboard unavailable.
    }
  };

  return (
    <section className="log-drawer">
      <div className="log-drawer-header">
        <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
          <ScrollText size={14} style={{ color: "var(--accent)" }} />
          <strong style={{ fontSize: 12 }}>{t.activityLogs}</strong>
          <span className="badge">{logs.length}</span>
          {warnCount > 0 && <span className="badge warn">{warnCount} warn</span>}
          {errorCount > 0 && <span className="badge err">{errorCount} error</span>}
          {logFilePath && (
            <span
              style={{
                fontSize: 10,
                color: "var(--muted)",
                maxWidth: 320,
                overflow: "hidden",
                textOverflow: "ellipsis",
                whiteSpace: "nowrap",
              }}
              title={logFilePath}
            >
              {logFilePath}
            </span>
          )}
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
          {(["ALL", "INFO", "WARN", "ERROR"] as LevelFilter[]).map((lv) => (
            <button
              key={lv}
              type="button"
              className={levelFilter === lv ? "active" : ""}
              style={{ padding: "2px 8px", fontSize: 11 }}
              onClick={() => setLevelFilter(lv)}
            >
              {lv}
            </button>
          ))}
          <input
            type="text"
            placeholder={t.filterLogs}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            style={{ width: 150, padding: "3px 7px", fontSize: 11 }}
          />
          <label
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 4,
              fontSize: 11,
              color: "var(--muted)",
              cursor: "pointer",
            }}
          >
            <input
              type="checkbox"
              checked={autoScroll}
              onChange={(e) => setAutoScroll(e.target.checked)}
            />
            {t.autoScroll}
          </label>
          <button
            type="button"
            style={{ padding: "3px 8px", fontSize: 11 }}
            onClick={handleCopy}
          >
            {copied ? <Check size={12} /> : <Copy size={12} />}
            {copied ? t.copied : t.copy}
          </button>
          <button
            type="button"
            className="danger"
            style={{ padding: "3px 8px", fontSize: 11 }}
            onClick={onClear}
          >
            <Trash2 size={12} /> {t.clear}
          </button>
          <button
            type="button"
            style={{ padding: "3px 8px", fontSize: 11 }}
            onClick={onClose}
          >
            <X size={12} />
          </button>
        </div>
      </div>

      <div className="log-drawer-body" ref={listRef}>
        {filtered.length === 0 ? (
          <div style={{ color: "var(--muted)", padding: "12px 6px", fontSize: 11 }}>
            {t.noLogsMatch}
          </div>
        ) : (
          filtered.map((entry) => (
            <div key={entry.id} className={`log-row level-${entry.level.toLowerCase()}`}>
              <span className="log-time">{entry.timestamp.split(" ")[1] ?? entry.timestamp}</span>
              <span className={`log-level level-${entry.level.toLowerCase()}`}>{entry.level}</span>
              <span className="log-scope">[{entry.scope}]</span>
              <span className="log-msg">
                {entry.message}
                {entry.detail && <span className="log-detail"> — {entry.detail}</span>}
              </span>
            </div>
          ))
        )}
      </div>
    </section>
  );
};
