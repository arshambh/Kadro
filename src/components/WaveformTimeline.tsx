import React, { useEffect, useMemo, useRef, useState } from "react";
import { AudioWaveform } from "lucide-react";
import type { SubtitleCue, WaveformData } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

interface WaveformTimelineProps {
  waveform: WaveformData | null;
  loading?: boolean;
  durationMs: number;
  currentTimeMs: number;
  cues: SubtitleCue[];
  activeCueId: string | null;
  onSeek: (timeMs: number) => void;
  onUpdateCuesLive: (cues: SubtitleCue[]) => void;
  onCommitCueTiming: (cues: SubtitleCue[]) => void;
  t: Translations;
}

const ZOOM_LEVELS = [1, 2, 4, 8] as const;
const MIN_CUE_DURATION_MS = 100;
const CANVAS_HEIGHT = 76;

interface DragState {
  cueIdx: number;
  edge: "left" | "right";
  latestCues: SubtitleCue[];
  changed: boolean;
}

export const WaveformTimeline: React.FC<WaveformTimelineProps> = ({
  waveform,
  loading = false,
  durationMs,
  currentTimeMs,
  cues,
  activeCueId,
  onSeek,
  onUpdateCuesLive,
  onCommitCueTiming,
  t,
}) => {
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const canvasBoxRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const dragRef = useRef<DragState | null>(null);
  const cuesRef = useRef<SubtitleCue[]>(cues);
  cuesRef.current = cues;

  const [zoom, setZoom] = useState<(typeof ZOOM_LEVELS)[number]>(1);
  const [viewportWidth, setViewportWidth] = useState(360);

  const safeDurationMs = useMemo(() => {
    const wfDur = waveform?.durationMs ?? 0;
    return Math.max(1000, durationMs, wfDur);
  }, [durationMs, waveform?.durationMs]);

  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width;
      if (w && w > 20) setViewportWidth(Math.floor(w));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const canvasWidth = Math.max(viewportWidth, Math.round(viewportWidth * zoom));

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    const targetW = Math.max(1, Math.round(canvasWidth * dpr));
    const targetH = Math.round(CANVAS_HEIGHT * dpr);
    if (canvas.width !== targetW || canvas.height !== targetH) {
      canvas.width = targetW;
      canvas.height = targetH;
    }

    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, canvasWidth, CANVAS_HEIGHT);

    // Center baseline
    const midY = (CANVAS_HEIGHT - 20) / 2 + 2;
    ctx.strokeStyle = "rgba(139, 149, 176, 0.2)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, midY);
    ctx.lineTo(canvasWidth, midY);
    ctx.stroke();

    // Waveform peaks
    const peaks = waveform?.peaks;
    if (peaks && peaks.length > 0) {
      const barStep = 2;
      const barWidth = 1.5;
      const maxAmp = (CANVAS_HEIGHT - 28) / 2;

      for (let x = 0; x < canvasWidth; x += barStep) {
        const startIdx = Math.floor((x / canvasWidth) * peaks.length);
        const endIdx = Math.max(
          startIdx + 1,
          Math.floor(((x + barStep) / canvasWidth) * peaks.length),
        );
        let peak = 0;
        for (let i = startIdx; i < endIdx && i < peaks.length; i++) {
          if (peaks[i] > peak) peak = peaks[i];
        }
        const clamped = Math.max(0.04, Math.min(1, peak));
        const h = clamped * maxAmp;
        ctx.fillStyle = "rgba(56, 189, 248, 0.55)";
        ctx.fillRect(x, midY - h, barWidth, h * 2);
      }
    }

    ctx.restore();
  }, [waveform, canvasWidth]);

  useEffect(() => {
    const handlePointerMove = (e: PointerEvent) => {
      const drag = dragRef.current;
      const box = canvasBoxRef.current;
      if (!drag || !box) return;

      const rect = box.getBoundingClientRect();
      if (rect.width <= 0) return;
      const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
      const targetMs = Math.round(ratio * safeDurationMs);

      const base = drag.latestCues;
      const cue = base[drag.cueIdx];
      if (!cue) return;

      let nextStart = cue.startMs;
      let nextEnd = cue.endMs;
      if (drag.edge === "left") {
        nextStart = Math.max(0, Math.min(targetMs, cue.endMs - MIN_CUE_DURATION_MS));
      } else {
        nextEnd = Math.min(
          safeDurationMs,
          Math.max(targetMs, cue.startMs + MIN_CUE_DURATION_MS),
        );
      }

      if (nextStart === cue.startMs && nextEnd === cue.endMs) return;

      const nextCues = [...base];
      nextCues[drag.cueIdx] = {
        ...cue,
        startMs: nextStart,
        endMs: nextEnd,
      };
      drag.latestCues = nextCues;
      drag.changed = true;
      onUpdateCuesLive(nextCues);
    };

    const handlePointerUp = () => {
      const drag = dragRef.current;
      if (!drag) return;
      dragRef.current = null;
      if (drag.changed) {
        onCommitCueTiming(drag.latestCues);
      }
    };

    window.addEventListener("pointermove", handlePointerMove);
    window.addEventListener("pointerup", handlePointerUp);
    window.addEventListener("pointercancel", handlePointerUp);
    return () => {
      window.removeEventListener("pointermove", handlePointerMove);
      window.removeEventListener("pointerup", handlePointerUp);
      window.removeEventListener("pointercancel", handlePointerUp);
    };
  }, [onCommitCueTiming, onUpdateCuesLive, safeDurationMs]);

  const handleCanvasClick = (e: React.MouseEvent<HTMLDivElement>) => {
    if (dragRef.current) return;
    const box = canvasBoxRef.current;
    if (!box) return;
    const rect = box.getBoundingClientRect();
    if (rect.width <= 0) return;
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    onSeek(Math.round(ratio * safeDurationMs));
  };

  const startEdgeDrag = (
    e: React.PointerEvent<HTMLDivElement>,
    cueIdx: number,
    edge: "left" | "right",
  ) => {
    e.preventDefault();
    e.stopPropagation();
    dragRef.current = {
      cueIdx,
      edge,
      latestCues: cuesRef.current,
      changed: false,
    };
  };

  const playheadPct = Math.max(0, Math.min(100, (currentTimeMs / safeDurationMs) * 100));

  return (
    <div className="waveform-wrap">
      <div className="waveform-header">
        <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
          <AudioWaveform size={13} style={{ color: "var(--accent)" }} />
          <span style={{ fontWeight: 600, color: "var(--text)" }}>{t.waveformTitle}</span>
          {loading ? (
            <span style={{ color: "var(--accent)" }}>{t.extractingWaveform}</span>
          ) : (
            <span>{t.waveformHint}</span>
          )}
        </div>

        <div className="waveform-zoom-controls">
          <span>{t.waveformZoom}:</span>
          {ZOOM_LEVELS.map((z) => (
            <button
              key={z}
              type="button"
              className={zoom === z ? "active" : ""}
              onClick={() => setZoom(z)}
              style={{ padding: "2px 6px", fontSize: 10 }}
            >
              {z}x
            </button>
          ))}
        </div>
      </div>

      <div className="waveform-scroll" ref={scrollRef} dir="ltr">
        <div
          ref={canvasBoxRef}
          className="waveform-canvas-box"
          style={{ width: canvasWidth }}
          onClick={handleCanvasClick}
        >
          <canvas ref={canvasRef} className="waveform-canvas" />

          {cues.map((cue, idx) => {
            const leftPct = Math.max(0, Math.min(100, (cue.startMs / safeDurationMs) * 100));
            const rightPct = Math.max(leftPct, Math.min(100, (cue.endMs / safeDurationMs) * 100));
            const widthPct = Math.max(0.2, rightPct - leftPct);
            const isActive =
              activeCueId !== null &&
              (activeCueId === String(cue.index) ||
                activeCueId === `${cue.index}-${cue.startMs}`);

            return (
              <div
                key={cue.index}
                className={`waveform-cue-bar ${isActive ? "active" : ""}`}
                style={{
                  left: `${leftPct}%`,
                  width: `${widthPct}%`,
                  minWidth: 14,
                }}
                onClick={(e) => {
                  e.stopPropagation();
                  onSeek(cue.startMs);
                }}
                title={`#${cue.index}: ${cue.text}`}
              >
                <div
                  className="waveform-cue-handle"
                  onPointerDown={(e) => startEdgeDrag(e, idx, "left")}
                />
                <span
                  style={{
                    fontSize: 10,
                    padding: "0 3px",
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    whiteSpace: "nowrap",
                    color: "var(--text)",
                    pointerEvents: "none",
                  }}
                >
                  #{cue.index}
                </span>
                <div
                  className="waveform-cue-handle"
                  onPointerDown={(e) => startEdgeDrag(e, idx, "right")}
                />
              </div>
            );
          })}

          <div
            className="waveform-playhead"
            style={{ left: `${playheadPct}%` }}
          />
        </div>
      </div>
    </div>
  );
};
