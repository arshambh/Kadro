import React from "react";
import { AlertTriangle, Download, Loader2, X } from "lucide-react";
import type { Translations } from "../i18n/translations";

export interface MissingModelItem {
  fileName: string;
  displayName: string;
  sizeMb: number;
}

export interface PreTranscribeModalProps {
  missingModels: MissingModelItem[];
  isDownloading: boolean;
  t: Translations;
  onConfirm: () => void;
  onCancel: () => void;
}

export const PreTranscribeModal: React.FC<PreTranscribeModalProps> = ({
  missingModels,
  isDownloading,
  t,
  onConfirm,
  onCancel,
}) => {
  const totalMb = missingModels.reduce((sum, item) => sum + (item.sizeMb || 0), 0);

  return (
    <div className="modal-backdrop">
      <div className="modal-card" style={{ width: "min(560px, 100%)" }}>
        <div className="pane-header" style={{ padding: "12px 16px" }}>
          <div style={{ fontSize: 15, fontWeight: 700, display: "flex", alignItems: "center", gap: 8 }}>
            <AlertTriangle size={16} style={{ color: "var(--warning)" }} />
            {t.preTranscribeTitle}
          </div>
          <button type="button" disabled={isDownloading} onClick={onCancel}>
            <X size={15} /> {t.close}
          </button>
        </div>

        <div className="modal-body">
          <p style={{ margin: 0, color: "var(--text)", lineHeight: 1.6 }}>
            {t.preTranscribeDesc}
          </p>

          <div className="pretranscribe-list">
            {missingModels.map((item) => (
              <div key={item.fileName} className="pretranscribe-item">
                <div style={{ minWidth: 0 }}>
                  <div style={{ fontWeight: 600 }}>{item.displayName}</div>
                  <div
                    style={{
                      fontSize: 11,
                      color: "var(--muted)",
                      direction: "ltr",
                      textAlign: "start",
                    }}
                  >
                    {item.fileName}
                  </div>
                </div>
                <span className="badge warn" dir="ltr">
                  ~{item.sizeMb.toFixed(1)} {t.downloadMiB}
                </span>
              </div>
            ))}
          </div>

          {totalMb > 0 && (
            <div style={{ fontSize: 11, color: "var(--muted)", textAlign: "end" }} dir="ltr">
              Total: ~{totalMb.toFixed(1)} {t.downloadMiB}
            </div>
          )}

          {isDownloading && (
            <div
              style={{
                marginTop: 10,
                display: "flex",
                alignItems: "center",
                gap: 8,
                color: "var(--accent)",
                fontSize: 12,
                fontWeight: 600,
              }}
            >
              <Loader2 size={14} className="spin" />
              <span>{t.downloadingRequiredFiles}</span>
            </div>
          )}
        </div>

        <div className="modal-footer">
          <button type="button" disabled={isDownloading} onClick={onCancel}>
            {t.cancel}
          </button>
          <button
            type="button"
            className="primary"
            disabled={isDownloading || missingModels.length === 0}
            onClick={onConfirm}
          >
            {isDownloading ? <Loader2 size={14} /> : <Download size={14} />}
            {isDownloading ? t.downloadingRequiredFiles : t.downloadAndContinue}
          </button>
        </div>
      </div>
    </div>
  );
};
