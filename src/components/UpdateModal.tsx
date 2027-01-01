import React from "react";
import { CheckCircle2, Download, RefreshCw, AlertTriangle, X } from "lucide-react";
import type { UpdateCheckResult } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

interface UpdateModalProps {
  updates: UpdateCheckResult | null;
  checking: boolean;
  busy: boolean;
  t: Translations;
  onClose: () => void;
  onRecheck: () => void;
  onDownloadFfmpeg: () => void;
  onDownloadTinyasr: () => void;
  onDownloadModel: (fileName: string) => void;
}

export const UpdateModal: React.FC<UpdateModalProps> = ({
  updates,
  checking,
  busy,
  t,
  onClose,
  onRecheck,
  onDownloadFfmpeg,
  onDownloadTinyasr,
  onDownloadModel,
}) => {
  const shortSha = (s: string | null) => (s ? s.slice(0, 7) : "?");

  return (
    <div className="modal-backdrop">
      <div className="modal-card" style={{ width: "min(760px, 100%)" }}>
        <div className="pane-header" style={{ padding: "12px 16px" }}>
          <div style={{ fontSize: 15, fontWeight: 700 }}>{t.updatesTitle}</div>
          <div style={{ display: "flex", gap: 6 }}>
            <button type="button" disabled={checking || busy} onClick={onRecheck}>
              <RefreshCw size={13} /> {t.recheckUpdates}
            </button>
            <button type="button" onClick={onClose}>
              <X size={15} /> {t.close}
            </button>
          </div>
        </div>

        <div className="modal-body">
          {checking && !updates ? (
            <div style={{ padding: 24, textAlign: "center", color: "var(--muted)" }}>
              {t.checkingUpdates}
            </div>
          ) : updates ? (
            <>
              {/* FFmpeg section */}
              <div className="model-row" style={{ flexDirection: "column", alignItems: "stretch" }}>
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                  <div style={{ fontWeight: 700 }}>{t.ffmpegUpdateHeading}</div>
                  {updates.ffmpeg.updateAvailable ? (
                    <span className="badge warn">
                      <AlertTriangle size={11} /> {t.updateAvailableLabel}
                    </span>
                  ) : updates.ffmpeg.installedInCore ? (
                    <span className="badge ok">
                      <CheckCircle2 size={11} /> {t.upToDateLabel}
                    </span>
                  ) : (
                    <span className="badge err">{t.coreMissing}</span>
                  )}
                </div>
                <div style={{ fontSize: 11, color: "var(--muted)", direction: "ltr", textAlign: "start" }}>
                  {t.coreDirLabel}: {updates.ffmpeg.coreDir}
                </div>
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8, flexWrap: "wrap", fontSize: 12 }}>
                  <span>
                    {updates.ffmpeg.installedInCore
                      ? `${t.coreInstalled}: ${updates.ffmpeg.installedTag ?? "custom"}`
                      : t.coreMissing}
                    {updates.ffmpeg.latestTag && (
                      <span style={{ color: "var(--muted)", marginInlineStart: 8 }}>
                        • {t.latestLabel}: {updates.ffmpeg.latestTag}
                        {updates.ffmpeg.downloadSizeBytes
                          ? ` (${(updates.ffmpeg.downloadSizeBytes / (1024 * 1024)).toFixed(0)} MiB)`
                          : ""}
                      </span>
                    )}
                  </span>
                  {(updates.ffmpeg.needsDownload || updates.ffmpeg.updateAvailable) && (
                    <button
                      type="button"
                      className="primary"
                      disabled={busy}
                      onClick={onDownloadFfmpeg}
                    >
                      <Download size={13} />
                      {updates.ffmpeg.installedInCore ? t.updateFfmpegNow : t.downloadFfmpegNow}
                    </button>
                  )}
                </div>
                {updates.ffmpeg.error && (
                  <div style={{ fontSize: 11, color: "#fca5a5", direction: "ltr" }}>
                    {updates.ffmpeg.error}
                  </div>
                )}
              </div>

              {/* Models section */}
              <div style={{ fontWeight: 700, color: "var(--accent)", margin: "14px 0 8px" }}>
                {t.modelsUpdateHeading}
              </div>
              {updates.models.length === 0 ? (
                <div style={{ color: "var(--muted)", fontSize: 12, marginBottom: 12 }}>
                  {t.allUpToDate}
                </div>
              ) : (
                updates.models.map((m) => (
                  <div key={m.fileName} className="model-row">
                    <div>
                      <div style={{ fontWeight: 600, display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                        {m.displayName}
                        {m.required && !m.installed && (
                          <span className="badge err">{t.requiredLabel}</span>
                        )}
                        {m.updateAvailable ? (
                          <span className="badge warn">{t.updateAvailableLabel}</span>
                        ) : m.installed ? (
                          <span className="badge ok">
                            <CheckCircle2 size={11} /> {t.upToDateLabel}
                          </span>
                        ) : null}
                      </div>
                      <div style={{ fontSize: 11, color: "var(--muted)", direction: "ltr", textAlign: "start" }}>
                        {m.fileName}
                        {m.remoteSizeBytes
                          ? ` • ${(m.remoteSizeBytes / (1024 * 1024)).toFixed(1)} MiB`
                          : ""}
                      </div>
                    </div>
                    {(!m.installed || m.updateAvailable) && (
                      <button
                        type="button"
                        className="primary"
                        disabled={busy}
                        onClick={() => onDownloadModel(m.fileName)}
                      >
                        <Download size={13} /> {m.installed ? t.updateBtn : t.download}
                      </button>
                    )}
                  </div>
                ))
              )}

              {/* tinyasr engine section */}
              <div className="model-row" style={{ flexDirection: "column", alignItems: "stretch", marginTop: 14 }}>
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                  <div style={{ fontWeight: 700 }}>{t.tinyasrHeading}</div>
                  {updates.tinyasr.updateAvailable ? (
                    <span className="badge warn">
                      <AlertTriangle size={11} /> {t.updateAvailableLabel}
                    </span>
                  ) : (
                    <span className="badge ok">
                      <CheckCircle2 size={11} /> {t.upToDateLabel}
                    </span>
                  )}
                </div>
                <div style={{ fontSize: 11, color: "var(--muted)", direction: "ltr", textAlign: "start" }}>
                  {t.tinyasrCurrent}: {shortSha(updates.tinyasr.currentCommit)}
                  {updates.tinyasr.latestCommit && (
                    <> • {t.tinyasrLatest}: {shortSha(updates.tinyasr.latestCommit)}</>
                  )}
                  {updates.tinyasr.latestMessage && <> — {updates.tinyasr.latestMessage}</>}
                </div>
                {updates.tinyasr.updateAvailable && (
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                    <div style={{ fontSize: 11, color: "#fde68a", lineHeight: 1.5, flex: 1 }}>
                      {t.tinyasrRebuildNote}
                    </div>
                    <button
                      type="button"
                      className="primary"
                      disabled={busy}
                      onClick={onDownloadTinyasr}
                    >
                      <Download size={13} /> tinyasr.dll
                    </button>
                  </div>
                )}
                {updates.tinyasr.error && (
                  <div style={{ fontSize: 11, color: "#fca5a5", direction: "ltr" }}>
                    {updates.tinyasr.error}
                  </div>
                )}
              </div>
            </>
          ) : null}
        </div>
      </div>
    </div>
  );
};
