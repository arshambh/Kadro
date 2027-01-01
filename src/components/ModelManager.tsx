import React, { useState } from "react";
import { CheckCircle2, Download, FolderOpen, HardDrive, Trash2, X } from "lucide-react";
import type {
  AppPathsInfo,
  FfmpegStatus,
  ModelPackInfo,
  PortableFolderKind,
} from "../types/subtitle";
import type { Translations } from "../i18n/translations";

interface ModelManagerProps {
  models: ModelPackInfo[];
  modelsDir: string;
  appPaths?: AppPathsInfo | null;
  ffmpegStatus: FfmpegStatus | null;
  customFfmpegPath: string;
  busy: boolean;
  t: Translations;
  onClose: () => void;
  onDownload: (fileName: string) => void;
  onDelete: (fileName: string) => void;
  onSaveFfmpegPath: (path: string) => void;
  onDownloadFfmpeg: () => void;
  onRefresh: () => void;
  onOpenFolder?: (kind: PortableFolderKind) => void;
}

export const ModelManager: React.FC<ModelManagerProps> = ({
  models,
  modelsDir,
  appPaths,
  ffmpegStatus,
  customFfmpegPath,
  busy,
  t,
  onClose,
  onDownload,
  onDelete,
  onSaveFfmpegPath,
  onDownloadFfmpeg,
  onRefresh,
  onOpenFolder,
}) => {
  const [ffPath, setFfPath] = useState(customFfmpegPath);
  const [filter, setFilter] = useState("");

  const q = filter.trim().toLowerCase();
  const visible = models.filter(
    (m) =>
      !q ||
      m.displayName.toLowerCase().includes(q) ||
      m.fileName.toLowerCase().includes(q) ||
      m.languages.some((l) => l.toLowerCase().includes(q)),
  );

  const grouped = [
    { title: t.groupCore, items: visible.filter((m) => m.priority === 0) },
    { title: t.groupFa, items: visible.filter((m) => m.priority === 1) },
    { title: t.groupEn, items: visible.filter((m) => m.priority === 2) },
    { title: t.groupOther, items: visible.filter((m) => m.priority >= 3) },
  ];

  const portableRows: { kind: PortableFolderKind; label: string; path: string }[] = appPaths
    ? [
        { kind: "app_root", label: t.folderAppRoot, path: appPaths.appRoot },
        { kind: "core", label: t.folderCore, path: appPaths.coreDir },
        { kind: "models", label: t.folderModels, path: appPaths.modelsDir },
        { kind: "fonts", label: t.folderFonts, path: appPaths.fontsDir },
        { kind: "logs", label: t.folderLogs, path: appPaths.logsDir },
        { kind: "projects", label: t.folderProjects, path: appPaths.projectsDir },
      ]
    : [];

  return (
    <div className="modal-backdrop">
      <div className="modal-card">
        <div className="pane-header" style={{ padding: "12px 16px" }}>
          <div style={{ fontSize: 15, fontWeight: 700 }}>{t.modelManagerTitle}</div>
          <button type="button" onClick={onClose}>
            <X size={15} /> {t.close}
          </button>
        </div>

        <div className="modal-body">
          {appPaths && (
            <div className="portable-paths-card">
              <div className="portable-paths-header">
                <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                  <HardDrive size={15} style={{ color: "var(--accent)" }} />
                  <span>{t.portableStorageTitle}</span>
                </div>
                <span className={`badge ${appPaths.writable ? "ok" : "err"}`}>
                  {appPaths.writable ? t.writableStatus : t.readOnlyStatus}
                </span>
              </div>

              {portableRows.map((row) => (
                <div key={row.kind} className="portable-path-row">
                  <span className="portable-path-label">{row.label}</span>
                  <span className="portable-path-value" title={row.path}>
                    {row.path}
                  </span>
                  {onOpenFolder && (
                    <button
                      type="button"
                      className="font-action-btn"
                      onClick={() => onOpenFolder(row.kind)}
                    >
                      <FolderOpen size={12} /> {t.openFolder}
                    </button>
                  )}
                </div>
              ))}
            </div>
          )}

          <div
            style={{
              border: "1px solid var(--border)",
              borderRadius: 10,
              padding: 12,
              background: "var(--bg)",
              marginBottom: 14,
              display: "flex",
              flexDirection: "column",
              gap: 8,
            }}
          >
            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}>
              <div style={{ fontWeight: 700 }}>{t.ffmpegSectionTitle}</div>
              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                <span className={`badge ${ffmpegStatus?.found ? "ok" : "err"}`}>
                  {ffmpegStatus?.found ? t.ffmpegReady : t.ffmpegMissingLabel}
                </span>
                {ffmpegStatus?.found && (
                  <span className={`badge ${ffmpegStatus.hasLibass ? "ok" : "warn"}`}>
                    {ffmpegStatus.hasLibass ? t.libassAvailable : t.pngFallbackActive}
                  </span>
                )}
                {ffmpegStatus?.hwEncoders.map((enc) => (
                  <span key={enc} className="badge ok">
                    {enc}
                  </span>
                ))}
              </div>
            </div>
            <div style={{ fontSize: 11, color: "var(--muted)", direction: "ltr", textAlign: "start" }}>
              {ffmpegStatus?.ffmpegPath
                ? `${ffmpegStatus.source}: ${ffmpegStatus.ffmpegPath}`
                : t.ffmpegNotFoundHint}
            </div>
            <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
              <input
                type="text"
                placeholder={t.customFfmpegPlaceholder}
                value={ffPath}
                onChange={(e) => setFfPath(e.target.value)}
                style={{ flex: 1, minWidth: 200, direction: "ltr" }}
              />
              <button type="button" onClick={() => onSaveFfmpegPath(ffPath)}>
                {t.savePath}
              </button>
              <button type="button" onClick={onRefresh}>
                {t.recheck}
              </button>
              <button
                type="button"
                className="primary"
                disabled={busy}
                onClick={onDownloadFfmpeg}
              >
                <Download size={13} /> {t.downloadPortableFfmpeg}
              </button>
            </div>
          </div>

          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              gap: 10,
              marginBottom: 12,
              flexWrap: "wrap",
            }}
          >
            <div style={{ fontSize: 11, color: "var(--muted)", display: "flex", alignItems: "center", gap: 6, direction: "ltr" }}>
              <FolderOpen size={13} /> {t.modelsDirLabel}: {modelsDir}
              {onOpenFolder && (
                <button
                  type="button"
                  className="font-action-btn"
                  onClick={() => onOpenFolder("models")}
                >
                  {t.openFolder}
                </button>
              )}
            </div>
            <input
              type="text"
              placeholder={t.filterLanguages}
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              style={{ width: 200 }}
            />
          </div>

          {grouped.map(
            (g) =>
              g.items.length > 0 && (
                <div key={g.title} style={{ marginBottom: 14 }}>
                  <div style={{ fontWeight: 700, fontSize: 12, color: "var(--accent)", marginBottom: 6 }}>
                    {g.title}
                  </div>
                  {g.items.map((m) => (
                    <div key={m.fileName} className="model-row">
                      <div>
                        <div style={{ fontWeight: 600, display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                          {m.displayName}
                          {m.installed && (
                            <span className="badge ok">
                              <CheckCircle2 size={11} /> {t.installed}
                            </span>
                          )}
                        </div>
                        <div style={{ fontSize: 11, color: "var(--muted)", marginTop: 2, direction: "ltr", textAlign: "start" }}>
                          {m.fileName} • ~{m.approxMb.toFixed(1)} {t.downloadMiB}
                          {m.sizeBytes
                            ? ` • ${(m.sizeBytes / (1024 * 1024)).toFixed(1)} ${t.unpackedMiB}`
                            : ""}
                        </div>
                      </div>
                      <div style={{ display: "flex", gap: 6 }}>
                        {m.installed ? (
                          <button
                            type="button"
                            className="danger"
                            disabled={busy}
                            onClick={() => onDelete(m.fileName)}
                          >
                            <Trash2 size={13} /> {t.deleteBtn}
                          </button>
                        ) : (
                          <button
                            type="button"
                            className="primary"
                            disabled={busy}
                            onClick={() => onDownload(m.fileName)}
                          >
                            <Download size={13} /> {t.download}
                          </button>
                        )}
                      </div>
                    </div>
                  ))}
                </div>
              ),
          )}
        </div>
      </div>
    </div>
  );
};
