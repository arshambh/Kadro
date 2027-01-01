import React from "react";
import { XCircle } from "lucide-react";
import type { ProgressEvent } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

interface ProgressBarProps {
  progress: ProgressEvent;
  t: Translations;
  onCancel: () => void;
}

function formatEta(seconds: number): string {
  const safe = Math.max(0, Math.round(seconds));
  const h = Math.floor(safe / 3600);
  const m = Math.floor((safe % 3600) / 60);
  const s = safe % 60;
  if (h > 0) {
    return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export const ProgressBar: React.FC<ProgressBarProps> = ({ progress, t, onCancel }) => {
  const hasSpeed =
    typeof progress.speedMbps === "number" &&
    Number.isFinite(progress.speedMbps) &&
    progress.speedMbps > 0;
  const hasEta =
    typeof progress.etaSeconds === "number" &&
    Number.isFinite(progress.etaSeconds) &&
    progress.etaSeconds >= 0;

  return (
    <div className="progress-bar-wrap">
      <span className="badge ok" style={{ textTransform: "uppercase" }}>
        {progress.stage}
      </span>
      <div style={{ minWidth: 180, fontWeight: 600 }}>
        {progress.message}
        {progress.detail && (
          <span style={{ color: "var(--muted)", fontWeight: 400, marginInlineStart: 8 }}>
            {progress.detail}
          </span>
        )}
      </div>
      <div className="progress-track">
        <div
          className="progress-fill"
          style={{ width: `${Math.max(2, Math.min(100, progress.percent))}%` }}
        />
      </div>
      {(hasSpeed || hasEta) && (
        <div className="progress-metrics">
          {hasSpeed && (
            <span className="progress-speed" dir="ltr">
              {t.speedMbpsFormat(progress.speedMbps as number)}
            </span>
          )}
          {hasEta && (
            <span className="progress-eta">
              {t.etaFormat(formatEta(progress.etaSeconds as number))}
            </span>
          )}
        </div>
      )}
      <span style={{ fontVariantNumeric: "tabular-nums", minWidth: 42, textAlign: "end" }}>
        {Math.round(progress.percent)}%
      </span>
      <button type="button" className="danger" onClick={onCancel}>
        <XCircle size={13} /> {t.cancel}
      </button>
    </div>
  );
};
