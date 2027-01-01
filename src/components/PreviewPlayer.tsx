import React, { useEffect, useMemo, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Pause, Play, RefreshCw } from "lucide-react";
import type {
  MediaInfo,
  SafeAreaGuide,
  SubtitleCue,
  SubtitleStyle,
  WordTiming,
} from "../types/subtitle";
import { detectDirectionClient, formatTimecode } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

const FONT_FALLBACK =
  '"Vazirmatn", "Inter", "Noto Sans", "Noto Sans Arabic", "Noto Sans CJK SC", "Noto Sans JP", "Noto Sans KR", "Noto Sans Devanagari", system-ui, sans-serif';

interface PreviewPlayerProps {
  media: MediaInfo;
  cues: SubtitleCue[];
  style: SubtitleStyle;
  safeArea: SafeAreaGuide;
  currentTimeMs: number;
  previewFrameUrl: string | null;
  t: Translations;
  onTimeChange: (ms: number) => void;
  onActiveCueChange: (idx: number | null) => void;
  onRequestFrame: (ms: number) => void;
  waveformSlot?: React.ReactNode;
}

interface PreviewWordToken {
  text: string;
  startMs: number;
  endMs: number;
  join: boolean;
  lineBreakBefore: boolean;
}

function hexToRgba(hex: string, opacity: number): string {
  const clean = hex.replace("#", "").trim();
  const r = clean.length >= 6 ? parseInt(clean.slice(0, 2), 16) : 12;
  const g = clean.length >= 6 ? parseInt(clean.slice(2, 4), 16) : 14;
  const b = clean.length >= 6 ? parseInt(clean.slice(4, 6), 16) : 18;
  return `rgba(${r}, ${g}, ${b}, ${Math.max(0, Math.min(1, opacity))})`;
}

function resolveCueWordTokens(cue: SubtitleCue): PreviewWordToken[] {
  if (cue.words.length > 0) {
    return cue.words.map((w: WordTiming) => ({
      text: w.text,
      startMs: w.startMs,
      endMs: w.endMs,
      join: w.join,
      lineBreakBefore: false,
    }));
  }

  const lines = cue.text.split("\n");
  const rawTokens: { text: string; lineBreakBefore: boolean }[] = [];
  for (let li = 0; li < lines.length; li++) {
    const words = lines[li].trim().split(/\s+/).filter(Boolean);
    for (let wi = 0; wi < words.length; wi++) {
      rawTokens.push({
        text: words[wi],
        lineBreakBefore: li > 0 && wi === 0,
      });
    }
  }

  if (rawTokens.length === 0) {
    return [];
  }

  const totalDur = Math.max(1, cue.endMs - cue.startMs);
  const weights = rawTokens.map((tok) => Math.max(1, tok.text.length));
  const totalWeight = weights.reduce((acc, w) => acc + w, 0);

  let cursorMs = cue.startMs;
  let accumulatedWeight = 0;

  return rawTokens.map((tok, idx) => {
    const startMs = cursorMs;
    accumulatedWeight += weights[idx];
    const endMs =
      idx === rawTokens.length - 1
        ? cue.endMs
        : Math.min(
            cue.endMs,
            Math.max(startMs + 1, cue.startMs + Math.round((accumulatedWeight / totalWeight) * totalDur)),
          );
    cursorMs = endMs;
    return {
      text: tok.text,
      startMs,
      endMs,
      join: false,
      lineBreakBefore: tok.lineBreakBefore,
    };
  });
}

function computeDeterministicAnimationTransform(
  cue: SubtitleCue,
  style: SubtitleStyle,
  currentTimeMs: number,
): { opacity: number; scale: number } {
  const animation = style.animation ?? "none";
  const dur = Math.max(1, cue.endMs - cue.startMs);
  const elapsed = Math.max(0, currentTimeMs - cue.startMs);
  const remaining = Math.max(0, cue.endMs - currentTimeMs);

  if (animation === "fade") {
    if (dur >= 450) {
      if (elapsed < 150) {
        return { opacity: 0.25 + 0.75 * (elapsed / 150), scale: 1 };
      }
      if (remaining < 150) {
        return { opacity: 0.25 + 0.75 * (remaining / 150), scale: 1 };
      }
      return { opacity: 1, scale: 1 };
    }
    if (dur >= 200) {
      const introEnd = dur * 0.3;
      if (elapsed < introEnd) {
        return { opacity: 0.55 + 0.45 * (elapsed / introEnd), scale: 1 };
      }
    }
    return { opacity: 1, scale: 1 };
  }

  if (animation === "pop") {
    if (dur >= 260) {
      if (elapsed < 120) {
        const s = 0.85 + (1.06 - 0.85) * (elapsed / 120);
        return { opacity: 1, scale: s };
      }
      if (elapsed < 200) {
        const s = 1.06 - (1.06 - 1.0) * ((elapsed - 120) / 80);
        return { opacity: 1, scale: s };
      }
      return { opacity: 1, scale: 1 };
    }
    if (dur >= 140) {
      const t1 = dur * 0.45;
      const t2 = dur * 0.75;
      if (elapsed < t1) {
        return { opacity: 1, scale: 0.9 + 0.15 * (elapsed / t1) };
      }
      if (elapsed < t2) {
        return { opacity: 1, scale: 1.05 - 0.05 * ((elapsed - t1) / (t2 - t1)) };
      }
    }
    return { opacity: 1, scale: 1 };
  }

  return { opacity: 1, scale: 1 };
}

function renderBidiTextNodes(text: string, dir: "rtl" | "ltr"): React.ReactNode {
  if (dir !== "rtl") {
    return text;
  }
  return text.split("\n").map((line, li) => (
    <React.Fragment key={li}>
      {li > 0 && <br />}
      {line.split(/([A-Za-z0-9][A-Za-z0-9._:/@+-]*)/g).map((part, pi) =>
        pi % 2 === 1 ? (
          <bdi key={pi} dir="ltr" style={{ unicodeBidi: "isolate" }}>
            {part}
          </bdi>
        ) : (
          <React.Fragment key={pi}>{part}</React.Fragment>
        ),
      )}
    </React.Fragment>
  ));
}

function renderInlineWordNodes(text: string, dir: "rtl" | "ltr"): React.ReactNode {
  if (dir !== "rtl") {
    return text;
  }
  return text.split(/([A-Za-z0-9][A-Za-z0-9._:/@+-]*)/g).map((part, pi) =>
    pi % 2 === 1 ? (
      <bdi key={pi} dir="ltr" style={{ unicodeBidi: "isolate" }}>
        {part}
      </bdi>
    ) : (
      <React.Fragment key={pi}>{part}</React.Fragment>
    ),
  );
}

export const PreviewPlayer: React.FC<PreviewPlayerProps> = ({
  media,
  cues,
  style,
  safeArea,
  currentTimeMs,
  previewFrameUrl,
  t,
  onTimeChange,
  onActiveCueChange,
  onRequestFrame,
  waveformSlot,
}) => {
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const frameBoxRef = useRef<HTMLDivElement | null>(null);
  const [playing, setPlaying] = useState(false);
  const [videoFailed, setVideoFailed] = useState(false);
  const [renderBoxWidth, setRenderBoxWidth] = useState(360);

  const srcUrl = useMemo(() => convertFileSrc(media.path), [media.path]);

  useEffect(() => {
    setVideoFailed(false);
  }, [media.path]);

  useEffect(() => {
    const el = frameBoxRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width;
      if (w && w > 20) setRenderBoxWidth(w);
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    const v = videoRef.current;
    if (!v) return;
    const target = currentTimeMs / 1000;
    if (Math.abs(v.currentTime - target) > 0.25) {
      v.currentTime = target;
    }
  }, [currentTimeMs]);

  const activeIdx = useMemo(() => {
    const idx = cues.findIndex((c) => currentTimeMs >= c.startMs && currentTimeMs <= c.endMs);
    return idx >= 0 ? idx : null;
  }, [cues, currentTimeMs]);

  useEffect(() => {
    onActiveCueChange(activeIdx);
  }, [activeIdx, onActiveCueChange]);

  const activeCue = activeIdx !== null ? cues[activeIdx] : null;
  const previewScale = renderBoxWidth / 1080;

  const fontSize = Math.max(10, style.fontSize * previewScale);
  const lineHeight = Math.max(13, style.lineHeight * previewScale);
  const padX = style.paddingX * previewScale;
  const padY = style.paddingY * previewScale;
  const radius = style.borderRadius * previewScale;
  const stroke = style.outlineWidth * previewScale;

  const togglePlay = () => {
    const v = videoRef.current;
    if (!v) return;
    if (v.paused) {
      v.play().catch(() => setVideoFailed(true));
      setPlaying(true);
    } else {
      v.pause();
      setPlaying(false);
    }
  };

  const renderCueContent = (cue: SubtitleCue) => {
    const isPillAnim = style.animation === "active_word_pill";
    const useWordTokens = isPillAnim || (style.karaokeEnabled && cue.words.length > 0);

    if (useWordTokens) {
      const wordTokens = resolveCueWordTokens(cue);
      if (wordTokens.length > 0) {
        const activeWordIdx = wordTokens.findIndex((w, i) => {
          const sMs = Math.max(cue.startMs, w.startMs);
          const eMs =
            i + 1 < wordTokens.length
              ? Math.min(cue.endMs, Math.max(sMs + 50, wordTokens[i + 1].startMs))
              : cue.endMs;
          return currentTimeMs >= sMs && currentTimeMs <= eMs;
        });

        const pillPadY = Math.max(1, Math.round(3 * previewScale));
        const pillPadX = Math.max(3, Math.round(8 * previewScale));
        const pillRadius = Math.max(4, Math.round(8 * previewScale));

        return wordTokens.map((w, i) => {
          const isCurrent = i === activeWordIdx;
          const prefix = w.lineBreakBefore ? <br /> : i > 0 && !w.join ? " " : null;

          if (isCurrent && isPillAnim) {
            return (
              <React.Fragment key={i}>
                {prefix}
                <span
                  style={{
                    display: "inline-block",
                    background: style.highlightColor,
                    color: "#0B0D14",
                    borderRadius: pillRadius,
                    padding: `${pillPadY}px ${pillPadX}px`,
                    lineHeight: 1.15,
                    WebkitTextStroke: "0px",
                    textShadow: "none",
                    unicodeBidi: "isolate",
                  }}
                >
                  {renderInlineWordNodes(w.text, cue.dir)}
                </span>
              </React.Fragment>
            );
          }

          return (
            <React.Fragment key={i}>
              {prefix}
              <span
                style={{
                  color: isCurrent && style.karaokeEnabled ? style.highlightColor : style.textColor,
                  unicodeBidi: "isolate",
                }}
              >
                {renderInlineWordNodes(w.text, cue.dir)}
              </span>
            </React.Fragment>
          );
        });
      }
    }

    return renderBidiTextNodes(cue.text, cue.dir);
  };

  const safeBottomPct =
    safeArea === "reels" ? 22 : safeArea === "shorts" ? 19 : safeArea === "tiktok" ? 24 : 0;
  const safeRightPct =
    safeArea === "reels" ? 14 : safeArea === "shorts" ? 15 : safeArea === "tiktok" ? 16 : 0;

  const animState = activeCue
    ? computeDeterministicAnimationTransform(activeCue, style, currentTimeMs)
    : { opacity: 1, scale: 1 };

  const dualLang = style.dualLang;
  const hasSecondary = Boolean(
    dualLang?.enabled && activeCue?.secondaryText && activeCue.secondaryText.trim().length > 0,
  );
  const secStyle = dualLang?.secondaryStyle;
  const secDir =
    hasSecondary && activeCue && secStyle
      ? activeCue.secondaryDir ?? detectDirectionClient(activeCue.secondaryText!, secStyle.direction)
      : "ltr";
  const secFontSize = secStyle ? Math.max(9, secStyle.fontSize * previewScale) : 12;
  const secLineHeight = Math.round(secFontSize * 1.32);
  const secStroke = secStyle ? secStyle.outlineWidth * previewScale : 0;
  const dualGapPx = dualLang ? Math.max(2, dualLang.gapPx * previewScale) : 0;

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%", minHeight: 0 }}>
      <div className="preview-stage" style={{ minHeight: waveformSlot ? 160 : undefined }}>
        {media.hasVideo ? (
          <div className="preview-frame-box" ref={frameBoxRef}>
            {!videoFailed ? (
              <video
                ref={videoRef}
                className="preview-media"
                src={srcUrl}
                playsInline
                onTimeUpdate={(e) => onTimeChange(Math.round(e.currentTarget.currentTime * 1000))}
                onPause={() => setPlaying(false)}
                onPlay={() => setPlaying(true)}
                onError={() => {
                  setVideoFailed(true);
                  onRequestFrame(currentTimeMs);
                }}
              />
            ) : previewFrameUrl ? (
              <img className="preview-media" src={previewFrameUrl} alt="Video frame preview" />
            ) : (
              <div style={{ padding: 36, color: "var(--muted)", textAlign: "center" }}>
                {t.previewLoading}
              </div>
            )}

            {safeArea !== "none" && (
              <>
                <div
                  style={{
                    position: "absolute",
                    left: 0,
                    right: 0,
                    bottom: 0,
                    height: `${safeBottomPct}%`,
                    background: "rgba(239, 68, 68, 0.16)",
                    borderTop: "1px dashed rgba(239, 68, 68, 0.8)",
                    pointerEvents: "none",
                  }}
                />
                <div
                  style={{
                    position: "absolute",
                    top: "30%",
                    right: 0,
                    bottom: `${safeBottomPct}%`,
                    width: `${safeRightPct}%`,
                    background: "rgba(245, 158, 11, 0.14)",
                    borderLeft: "1px dashed rgba(245, 158, 11, 0.8)",
                    pointerEvents: "none",
                  }}
                />
              </>
            )}

            {activeCue && (
              <div
                className="preview-subtitle-anchor"
                style={{ top: `${style.yPercent}%` }}
              >
                <div
                  style={{
                    maxWidth: `${style.maxWidthPct}%`,
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "center",
                    gap: hasSecondary ? `${dualGapPx}px` : undefined,
                    opacity: animState.opacity,
                    transform:
                      Math.abs(animState.scale - 1) > 0.001
                        ? `scale(${animState.scale.toFixed(3)})`
                        : undefined,
                    transformOrigin: "center center",
                  }}
                >
                  <div
                    dir={activeCue.dir}
                    style={{
                      textAlign: "center",
                      unicodeBidi: "plaintext",
                      fontFamily: `"${style.fontFamily}", ${FONT_FALLBACK}`,
                      fontSize,
                      lineHeight: `${lineHeight}px`,
                      fontWeight: style.fontWeight,
                      color: style.textColor,
                      padding: `${padY}px ${padX}px`,
                      borderRadius: radius,
                      background:
                        style.bgOpacity > 0.01 ? hexToRgba(style.bgColor, style.bgOpacity) : "transparent",
                      boxShadow:
                        style.shadowEnabled && style.bgOpacity > 0.01
                          ? "0 3px 18px rgba(0,0,0,0.55)"
                          : undefined,
                      textShadow:
                        style.shadowEnabled && style.bgOpacity <= 0.01
                          ? "0 2px 10px rgba(0,0,0,0.75)"
                          : undefined,
                      WebkitTextStroke: stroke > 0.1 ? `${stroke}px ${style.outlineColor}` : undefined,
                      paintOrder: stroke > 0.1 ? "stroke fill" : undefined,
                      whiteSpace: "pre-wrap",
                    }}
                  >
                    {renderCueContent(activeCue)}
                  </div>

                  {hasSecondary && secStyle && (
                    <div
                      dir={secDir}
                      style={{
                        textAlign: "center",
                        unicodeBidi: "plaintext",
                        fontFamily: `"${secStyle.fontFamily}", ${FONT_FALLBACK}`,
                        fontSize: secFontSize,
                        lineHeight: `${secLineHeight}px`,
                        fontWeight: secStyle.fontWeight,
                        color: secStyle.textColor,
                        textShadow: style.shadowEnabled ? "0 2px 8px rgba(0,0,0,0.8)" : undefined,
                        WebkitTextStroke:
                          secStroke > 0.1 ? `${secStroke}px ${secStyle.outlineColor}` : undefined,
                        paintOrder: secStroke > 0.1 ? "stroke fill" : undefined,
                        whiteSpace: "pre-wrap",
                      }}
                    >
                      {renderBidiTextNodes(activeCue.secondaryText!, secDir)}
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>
        ) : (
          <div style={{ textAlign: "center", padding: 32, color: "var(--muted)" }}>
            <div style={{ fontWeight: 700, color: "var(--text)", marginBottom: 8 }}>
              {t.audioOnlyFile}: {media.fileName}
            </div>
            <div style={{ fontSize: 12 }}>
              {t.duration}: {formatTimecode(media.durationMs)} • {t.audioOnlyHint}
            </div>
            {activeCue && (
              <div
                style={{
                  marginTop: 24,
                  display: "inline-flex",
                  flexDirection: "column",
                  alignItems: "center",
                  gap: hasSecondary ? 6 : 0,
                  background: "var(--surface)",
                  padding: "12px 18px",
                  borderRadius: 12,
                  opacity: animState.opacity,
                  transform:
                    Math.abs(animState.scale - 1) > 0.001
                      ? `scale(${animState.scale.toFixed(3)})`
                      : undefined,
                }}
              >
                <div
                  dir={activeCue.dir}
                  style={{
                    fontSize: 18,
                    color: style.textColor,
                    fontFamily: `"${style.fontFamily}", ${FONT_FALLBACK}`,
                  }}
                >
                  {renderCueContent(activeCue)}
                </div>
                {hasSecondary && secStyle && (
                  <div
                    dir={secDir}
                    style={{
                      fontSize: 14,
                      color: secStyle.textColor,
                      fontFamily: `"${secStyle.fontFamily}", ${FONT_FALLBACK}`,
                    }}
                  >
                    {renderBidiTextNodes(activeCue.secondaryText!, secDir)}
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </div>

      <div className="preview-controls">
        {media.hasVideo && !videoFailed && (
          <button type="button" onClick={togglePlay}>
            {playing ? <Pause size={14} /> : <Play size={14} />}
          </button>
        )}
        <span style={{ fontVariantNumeric: "tabular-nums", fontSize: 11, color: "var(--muted)", minWidth: 82 }}>
          {formatTimecode(currentTimeMs)}
        </span>
        <input
          type="range"
          min={0}
          max={Math.max(1000, media.durationMs)}
          value={Math.min(currentTimeMs, Math.max(1000, media.durationMs))}
          onChange={(e) => onTimeChange(Number(e.target.value))}
          style={{ flex: 1, accentColor: "var(--accent)" }}
        />
        <span style={{ fontVariantNumeric: "tabular-nums", fontSize: 11, color: "var(--muted)", minWidth: 82, textAlign: "right" }}>
          {formatTimecode(media.durationMs)}
        </span>
        {media.hasVideo && (
          <button
            type="button"
            title={t.grabFrameTitle}
            onClick={() => onRequestFrame(currentTimeMs)}
          >
            <RefreshCw size={13} />
          </button>
        )}
      </div>

      {waveformSlot}
    </div>
  );
};
