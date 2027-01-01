import React, { useState } from "react";
import { FileText, Film, Music, Type, Upload } from "lucide-react";
import type { Translations } from "../i18n/translations";

interface DropZoneProps {
  onPickFile: () => void;
  onImportSubtitle?: () => void;
  isDraggingFile?: boolean;
  disabled?: boolean;
  t: Translations;
}

export const DropZone: React.FC<DropZoneProps> = ({
  onPickFile,
  onImportSubtitle,
  isDraggingFile = false,
  disabled,
  t,
}) => {
  const [localDragging, setLocalDragging] = useState(false);
  const dragging = Boolean(isDraggingFile || localDragging);

  return (
    <div
      className={`dropzone ${dragging ? "dragging" : ""}`}
      role="button"
      tabIndex={0}
      onClick={() => !disabled && onPickFile()}
      onKeyDown={(e) => {
        if (!disabled && (e.key === "Enter" || e.key === " ")) {
          onPickFile();
        }
      }}
      onDragOver={(e) => {
        e.preventDefault();
        if (!disabled) setLocalDragging(true);
      }}
      onDragLeave={() => setLocalDragging(false)}
      onDrop={(e) => {
        e.preventDefault();
        setLocalDragging(false);
      }}
    >
      <div style={{ display: "flex", gap: 10, color: "var(--accent)" }}>
        <Film size={28} />
        <Music size={28} />
        <FileText size={28} />
        <Type size={28} />
      </div>
      <div style={{ fontSize: 15, fontWeight: 700 }}>
        {dragging ? t.dropOverlayTitle : t.dropTitle}
      </div>
      <div style={{ color: "var(--muted)", fontSize: 12, maxWidth: 360, lineHeight: 1.6 }}>
        {t.dropDesc}
      </div>
      <div style={{ color: "var(--muted)", fontSize: 11, maxWidth: 360, lineHeight: 1.5 }}>
        {t.dropOverlayDesc}
      </div>
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", justifyContent: "center", marginTop: 6 }}>
        <button
          type="button"
          className="primary"
          disabled={disabled}
          onClick={(e) => {
            e.stopPropagation();
            if (!disabled) onPickFile();
          }}
        >
          <Upload size={14} /> {t.browseMedia}
        </button>
        {onImportSubtitle && (
          <button
            type="button"
            disabled={disabled}
            onClick={(e) => {
              e.stopPropagation();
              if (!disabled) onImportSubtitle();
            }}
          >
            <FileText size={14} /> {t.importSubtitles}
          </button>
        )}
      </div>
    </div>
  );
};
