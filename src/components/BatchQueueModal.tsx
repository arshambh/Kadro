import React from "react";
import {
  FolderOpen,
  Layers,
  Play,
  Plus,
  RotateCcw,
  Trash2,
  X,
  XCircle,
} from "lucide-react";
import type {
  BatchActionMode,
  BatchItemState,
  BatchQueueItem,
} from "../types/subtitle";
import type { Translations } from "../i18n/translations";

export interface BatchQueueModalProps {
  items: BatchQueueItem[];
  outputDir: string | null;
  actionMode: BatchActionMode;
  isRunning: boolean;
  t: Translations;
  onAddVideos: () => void;
  onPickOutputDir: () => void;
  onClearOutputDir: () => void;
  onActionModeChange: (mode: BatchActionMode) => void;
  onRemoveItem: (id: string) => void;
  onStart: () => void;
  onCancel: () => void;
  onClearCompleted: () => void;
  onClose: () => void;
}

function getStatusBadge(
  status: BatchItemState,
  t: Translations,
): { cls: string; label: string } {
  switch (status) {
    case "inspecting":
      return { cls: "active", label: t.batchStatusInspecting };
    case "transcribing":
      return { cls: "active", label: t.batchStatusTranscribing };
    case "rasterizing":
      return { cls: "active", label: t.batchStatusRasterizing };
    case "rendering":
      return { cls: "active", label: t.batchStatusRendering };
    case "done":
      return { cls: "done", label: t.batchStatusDone };
    case "error":
      return { cls: "error", label: t.batchStatusError };
    case "cancelled":
      return { cls: "cancelled", label: t.batchStatusCancelled };
    case "pending":
    default:
      return { cls: "pending", label: t.batchStatusPending };
  }
}

export const BatchQueueModal: React.FC<BatchQueueModalProps> = ({
  items,
  outputDir,
  actionMode,
  isRunning,
  t,
  onAddVideos,
  onPickOutputDir,
  onClearOutputDir,
  onActionModeChange,
  onRemoveItem,
  onStart,
  onCancel,
  onClearCompleted,
  onClose,
}) => {
  const total = items.length;
  const done = items.filter((i) => i.status === "done").length;
  const failed = items.filter((i) => i.status === "error").length;
  const pending = items.filter((i) => i.status === "pending").length;
  const hasCompleted = items.some(
    (i) => i.status === "done" || i.status === "error" || i.status === "cancelled",
  );

  return (
    <div className="modal-backdrop">
      <div className="modal-card" style={{ width: "min(860px, 100%)" }}>
        <div className="pane-header" style={{ padding: "12px 16px" }}>
          <div style={{ fontSize: 15, fontWeight: 700, display: "flex", alignItems: "center", gap: 8 }}>
            <Layers size={16} style={{ color: "var(--accent)" }} />
            {t.batchQueueTitle}
            <span className="badge">{total}</span>
          </div>
          <button type="button" onClick={onClose}>
            <X size={15} /> {t.close}
          </button>
        </div>

        <div className="modal-body">
          <div className="batch-toolbar">
            <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
              <button type="button" className="primary" disabled={isRunning} onClick={onAddVideos}>
                <Plus size={14} /> {t.batchAddVideos}
              </button>

              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                <span className="style-label">{t.batchActionMode}:</span>
                <select
                  value={actionMode}
                  disabled={isRunning}
                  onChange={(e) => onActionModeChange(e.target.value as BatchActionMode)}
                >
                  <option value="transcribe_and_render">{t.batchActionRender}</option>
                  <option value="transcribe_and_srt">{t.batchActionSrt}</option>
                </select>
              </div>
            </div>

            <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
              <span className="style-label">{t.batchOutputFolder}:</span>
              <span
                className="badge"
                dir={outputDir ? "ltr" : undefined}
                title={outputDir ?? t.batchSameAsSource}
                style={{
                  maxWidth: 240,
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  whiteSpace: "nowrap",
                }}
              >
                {outputDir ?? t.batchSameAsSource}
              </span>
              <button type="button" disabled={isRunning} onClick={onPickOutputDir}>
                <FolderOpen size={13} /> {t.batchBrowseFolder}
              </button>
              {outputDir && (
                <button
                  type="button"
                  disabled={isRunning}
                  onClick={onClearOutputDir}
                  title={t.batchSameAsSource}
                >
                  <RotateCcw size={13} /> {t.batchSameAsSource}
                </button>
              )}
            </div>
          </div>

          {items.length === 0 ? (
            <div style={{ padding: "32px 16px", textAlign: "center", color: "var(--muted)" }}>
              {t.batchEmptyHint}
            </div>
          ) : (
            <div className="batch-list">
              {items.map((item) => {
                const badge = getStatusBadge(item.status, t);
                const pct = Math.max(0, Math.min(100, Math.round(item.progressPct)));
                const isActive =
                  item.status === "inspecting" ||
                  item.status === "transcribing" ||
                  item.status === "rasterizing" ||
                  item.status === "rendering";

                return (
                  <div key={item.id} className="batch-row">
                    <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 5 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                        <span style={{ fontWeight: 600 }} dir="ltr">
                          {item.fileName}
                        </span>
                        <span className={`batch-status-badge ${badge.cls}`}>{badge.label}</span>
                        <span className="badge" style={{ fontSize: 10 }}>
                          {item.action === "transcribe_and_srt"
                            ? t.batchActionSrt
                            : t.batchActionRender}
                        </span>
                      </div>

                      {(isActive || item.progressPct > 0 || item.status === "done") && (
                        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                          <div className="progress-track" style={{ height: 6 }}>
                            <div className="progress-fill" style={{ width: `${pct}%` }} />
                          </div>
                          <span
                            style={{
                              fontSize: 11,
                              color: "var(--muted)",
                              fontVariantNumeric: "tabular-nums",
                              minWidth: 34,
                              textAlign: "end",
                            }}
                          >
                            {pct}%
                          </span>
                        </div>
                      )}

                      {item.message && !item.error && (
                        <div style={{ fontSize: 11, color: "var(--muted)" }}>{item.message}</div>
                      )}
                      {item.outputPath && (
                        <div
                          style={{
                            fontSize: 11,
                            color: "#86efac",
                            direction: "ltr",
                            textAlign: "start",
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                            whiteSpace: "nowrap",
                          }}
                          title={item.outputPath}
                        >
                          → {item.outputPath}
                        </div>
                      )}
                      {item.error && (
                        <div
                          style={{
                            fontSize: 11,
                            color: "#fca5a5",
                            direction: "ltr",
                            textAlign: "start",
                            wordBreak: "break-word",
                          }}
                        >
                          {item.error}
                        </div>
                      )}
                    </div>

                    {!isRunning && !isActive && (
                      <button
                        type="button"
                        className="danger"
                        onClick={() => onRemoveItem(item.id)}
                        title={t.deleteBtn}
                      >
                        <Trash2 size={13} />
                      </button>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </div>

        <div className="modal-footer" style={{ justifyContent: "space-between", flexWrap: "wrap" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12, color: "var(--muted)" }}>
            <span>{t.batchProgressSummary(done, total, failed)}</span>
            {pending > 0 && (
              <span className="badge">{t.batchStatusPending}: {pending}</span>
            )}
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
            <button
              type="button"
              disabled={isRunning || !hasCompleted}
              onClick={onClearCompleted}
            >
              <Trash2 size={13} /> {t.batchClearCompleted}
            </button>
            <button
              type="button"
              className="danger"
              disabled={!isRunning && pending === 0}
              onClick={onCancel}
            >
              <XCircle size={13} /> {t.batchCancelPending}
            </button>
            <button
              type="button"
              className="primary"
              disabled={isRunning || pending === 0}
              onClick={onStart}
            >
              <Play size={13} /> {t.batchStart}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
