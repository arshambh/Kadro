import React from "react";
import { Clock, FolderOpen, Subtitles, Trash2, X } from "lucide-react";
import type { ProjectSummary } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

export interface ProjectsModalProps {
  projects: ProjectSummary[];
  busy?: boolean;
  t: Translations;
  onLoadProject: (id: string) => void;
  onDeleteProject: (id: string) => void;
  onOpenProjectsFolder: () => void;
  onClose: () => void;
}

function formatUpdatedAt(ms: number): string {
  if (!ms || !Number.isFinite(ms)) return "";
  try {
    return new Date(ms).toLocaleString(undefined, {
      year: "numeric",
      month: "short",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return "";
  }
}

export const ProjectsModal: React.FC<ProjectsModalProps> = ({
  projects,
  busy = false,
  t,
  onLoadProject,
  onDeleteProject,
  onOpenProjectsFolder,
  onClose,
}) => {
  return (
    <div className="modal-backdrop">
      <div className="modal-card" style={{ width: "min(740px, 100%)" }}>
        <div className="pane-header" style={{ padding: "12px 16px" }}>
          <div style={{ fontSize: 15, fontWeight: 700, display: "flex", alignItems: "center", gap: 8 }}>
            <Subtitles size={16} style={{ color: "var(--accent)" }} />
            {t.projectsTitle}
            <span className="badge ok">{t.autoSavedBadge}</span>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <button type="button" onClick={onOpenProjectsFolder}>
              <FolderOpen size={14} /> {t.openProjectsFolder}
            </button>
            <button type="button" onClick={onClose}>
              <X size={15} /> {t.close}
            </button>
          </div>
        </div>

        <div className="modal-body">
          {projects.length === 0 ? (
            <div style={{ padding: "28px 12px", textAlign: "center", color: "var(--muted)" }}>
              {t.noProjectsHint}
            </div>
          ) : (
            <div className="projects-list">
              {projects.map((p) => (
                <div key={p.id} className="project-row">
                  <div className="project-meta">
                    <div className="project-title-row">
                      <span>{p.name}</span>
                      {p.mediaFileName ? (
                        <span className="badge" dir="ltr">
                          {p.mediaFileName}
                        </span>
                      ) : (
                        <span className="badge warn">{t.subtitleOnlyBadge}</span>
                      )}
                      <span className="badge ok">{t.cueCountLabel(p.cueCount)}</span>
                    </div>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 6,
                        fontSize: 11,
                        color: "var(--muted)",
                      }}
                    >
                      <Clock size={11} />
                      <span>{formatUpdatedAt(p.updatedAtMs)}</span>
                      {p.mediaPath && (
                        <span
                          dir="ltr"
                          title={p.mediaPath}
                          style={{
                            maxWidth: 320,
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                            whiteSpace: "nowrap",
                          }}
                        >
                          • {p.mediaPath}
                        </span>
                      )}
                    </div>
                  </div>

                  <div style={{ display: "flex", alignItems: "center", gap: 6, flexShrink: 0 }}>
                    <button
                      type="button"
                      className="primary"
                      disabled={busy}
                      onClick={() => onLoadProject(p.id)}
                    >
                      {t.openProject}
                    </button>
                    <button
                      type="button"
                      className="danger"
                      disabled={busy}
                      onClick={() => onDeleteProject(p.id)}
                      title={t.deleteProject}
                    >
                      <Trash2 size={13} /> {t.deleteProject}
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
