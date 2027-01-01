import type {
  FontInfo,
  OverlayStripInput,
  SubtitleCue,
  SubtitleStyle,
  WordTiming,
} from "../types/subtitle";
import { detectDirectionClient } from "../types/subtitle";
import { buildSvgFontFaceCss } from "../utils/fontRegistry";

const FONT_FALLBACK =
  '"Vazirmatn", "Inter", "Noto Sans", "Noto Sans Arabic", "Noto Sans CJK SC", "Noto Sans JP", "Noto Sans KR", "Noto Sans Devanagari", system-ui, sans-serif';

interface ResolvedWordToken {
  text: string;
  startMs: number;
  endMs: number;
  join: boolean;
  lineBreakBefore: boolean;
}

interface AnimationStep {
  startMs: number;
  endMs: number;
  alpha: number;
  scale: number;
}

function hexToRgba(hex: string, opacity: number): string {
  const clean = hex.replace("#", "").trim();
  const r = clean.length >= 6 ? parseInt(clean.slice(0, 2), 16) : 12;
  const g = clean.length >= 6 ? parseInt(clean.slice(2, 4), 16) : 14;
  const b = clean.length >= 6 ? parseInt(clean.slice(4, 6), 16) : 18;
  return `rgba(${r}, ${g}, ${b}, ${Math.max(0, Math.min(1, opacity))})`;
}

function escapeXml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

/**
 * Formats plain text for HTML/SVG inside an RTL/LTR cue while isolating embedded Latin/number runs
 * so brands (e.g., HelmX, Antigravity) and numbers never reorder inside Persian text.
 */
function formatBidiRunsHtml(text: string, dir: "rtl" | "ltr"): string {
  if (dir !== "rtl") {
    return escapeXml(text).replace(/\n/g, "<br/>");
  }
  const lines = text.split("\n").map((line) => {
    const parts = line.split(/([A-Za-z0-9][A-Za-z0-9._:/@+-]*)/g);
    return parts
      .map((part, i) => {
        if (i % 2 === 1) {
          return `<bdi dir="ltr" style="unicode-bidi:isolate">${escapeXml(part)}</bdi>`;
        }
        return escapeXml(part);
      })
      .join("");
  });
  return lines.join("<br/>");
}

function formatInlineWordHtml(text: string, dir: "rtl" | "ltr"): string {
  if (dir !== "rtl") {
    return escapeXml(text);
  }
  const parts = text.split(/([A-Za-z0-9][A-Za-z0-9._:/@+-]*)/g);
  return parts
    .map((part, i) => {
      if (i % 2 === 1) {
        return `<bdi dir="ltr" style="unicode-bidi:isolate">${escapeXml(part)}</bdi>`;
      }
      return escapeXml(part);
    })
    .join("");
}

/**
 * Resolves per-word timings for `active_word_pill` or `karaokeEnabled`.
 * If `cue.words` is empty (e.g., imported SRT/VTT/ASS), splits `cue.text` by whitespace
 * with proportional timestamps across `[cue.startMs, cue.endMs]`.
 */
function resolveCueWordTokens(cue: SubtitleCue): ResolvedWordToken[] {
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

function buildSafeCueInnerHtml(
  cue: SubtitleCue,
  style: SubtitleStyle,
  activeWordIndex: number | null,
  scale: number,
  wordTokens: ResolvedWordToken[],
): string {
  const isPillAnim = style.animation === "active_word_pill";

  if ((isPillAnim || style.karaokeEnabled) && wordTokens.length > 0 && activeWordIndex !== null) {
    const pillPadY = Math.max(1, Math.round(3 * scale));
    const pillPadX = Math.max(3, Math.round(8 * scale));
    const pillRadius = Math.max(4, Math.round(8 * scale));

    return wordTokens
      .map((w, idx) => {
        const prefix = w.lineBreakBefore ? "<br/>" : idx > 0 && !w.join ? " " : "";
        const txtHtml = formatInlineWordHtml(w.text, cue.dir);
        if (idx === activeWordIndex) {
          if (isPillAnim) {
            return `${prefix}<span style="display:inline-block;background:${style.highlightColor};color:#0B0D14;border-radius:${pillRadius}px;padding:${pillPadY}px ${pillPadX}px;line-height:1.15;-webkit-text-stroke:0;text-shadow:none;unicode-bidi:isolate">${txtHtml}</span>`;
          }
          return `${prefix}<span style="color:${style.highlightColor};unicode-bidi:isolate">${txtHtml}</span>`;
        }
        return `${prefix}<span style="color:${style.textColor};unicode-bidi:isolate">${txtHtml}</span>`;
      })
      .join("");
  }

  return formatBidiRunsHtml(cue.text, cue.dir);
}

function buildFadeSteps(startMs: number, endMs: number): AnimationStep[] {
  const dur = endMs - startMs;
  if (dur >= 450) {
    // 3 intro alpha steps (0..150ms) + steady + 2 outro alpha steps (endMs-150..endMs)
    return [
      { startMs, endMs: startMs + 50, alpha: 0.25, scale: 1 },
      { startMs: startMs + 50, endMs: startMs + 100, alpha: 0.58, scale: 1 },
      { startMs: startMs + 100, endMs: startMs + 150, alpha: 0.88, scale: 1 },
      { startMs: startMs + 150, endMs: endMs - 150, alpha: 1, scale: 1 },
      { startMs: endMs - 150, endMs: endMs - 75, alpha: 0.65, scale: 1 },
      { startMs: endMs - 75, endMs, alpha: 0.25, scale: 1 },
    ];
  }
  if (dur >= 200) {
    const introEnd = startMs + Math.round(dur * 0.3);
    return [
      { startMs, endMs: introEnd, alpha: 0.55, scale: 1 },
      { startMs: introEnd, endMs, alpha: 1, scale: 1 },
    ];
  }
  return [{ startMs, endMs, alpha: 1, scale: 1 }];
}

function buildPopSteps(startMs: number, endMs: number): AnimationStep[] {
  const dur = endMs - startMs;
  if (dur >= 260) {
    // 3 intro scale steps (0..120ms: 0.85->1.06, 120..200ms: 1.06->1.00) + 1 steady strip
    return [
      { startMs, endMs: startMs + 60, alpha: 1, scale: 0.85 },
      { startMs: startMs + 60, endMs: startMs + 120, alpha: 1, scale: 1.06 },
      { startMs: startMs + 120, endMs: startMs + 200, alpha: 1, scale: 1.02 },
      { startMs: startMs + 200, endMs, alpha: 1, scale: 1 },
    ];
  }
  if (dur >= 140) {
    const t1 = startMs + Math.round(dur * 0.35);
    const t2 = startMs + Math.round(dur * 0.7);
    return [
      { startMs, endMs: t1, alpha: 1, scale: 0.9 },
      { startMs: t1, endMs: t2, alpha: 1, scale: 1.05 },
      { startMs: t2, endMs, alpha: 1, scale: 1 },
    ];
  }
  return [{ startMs, endMs, alpha: 1, scale: 1 }];
}

/**
 * Renders an empty transparent RGBA PNG strip (`sub_000.png`).
 */
export function renderBlankStrip(width: number, height: number): string {
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(16, Math.round(width));
  canvas.height = Math.max(16, Math.round(height));
  const ctx = canvas.getContext("2d");
  ctx?.clearRect(0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/png");
}

/**
 * Rasterizes a single subtitle cue using the Tauri WebView's native browser text engine
 * (SVG foreignObject -> HTML5 Canvas RGBA PNG) so Persian RTL letter joining, ZWNJ (\u200c),
 * bidi isolation, rounded CSS pill, outline, drop shadow, and dual-language layout render
 * identically on Windows WebView2, macOS WebKit, and Linux WebKitGTK.
 */
async function rasterizeCueStrip(
  cue: SubtitleCue,
  style: SubtitleStyle,
  videoWidth: number,
  stripHeight: number,
  activeWordIndex: number | null,
  wordTokens: ResolvedWordToken[],
  svgFontFaceCss: string,
  alpha = 1,
  scaleFactor = 1,
): Promise<string> {
  const w = Math.max(64, Math.round(videoWidth));
  const h = Math.max(64, Math.round(stripHeight));
  const scale = Math.max(0.4, w / 1080);

  const fontSize = Math.round(style.fontSize * scale);
  const lineHeight = Math.round(style.lineHeight * scale);
  const padX = Math.round(style.paddingX * scale);
  const padY = Math.round(style.paddingY * scale);
  const radius = Math.round(style.borderRadius * scale);
  const maxWidth = Math.round((w * style.maxWidthPct) / 100);
  const outlinePx = style.outlineWidth * scale;

  const hasBg = style.bgOpacity > 0.01;
  const bgCss = hasBg ? `background:${hexToRgba(style.bgColor, style.bgOpacity)};` : "";
  const shadowCss = style.shadowEnabled
    ? hasBg
      ? `box-shadow:0 ${Math.round(3 * scale)}px ${Math.round(18 * scale)}px rgba(0,0,0,0.55);`
      : `text-shadow:0 ${Math.round(2 * scale)}px ${Math.round(10 * scale)}px rgba(0,0,0,0.75);`
    : "";
  const strokeCss =
    outlinePx > 0.1
      ? `-webkit-text-stroke:${outlinePx.toFixed(1)}px ${style.outlineColor};paint-order:stroke fill;`
      : "";

  const fontStack = `"${style.fontFamily}", ${FONT_FALLBACK}`;
  const innerHtml = buildSafeCueInnerHtml(cue, style, activeWordIndex, scale, wordTokens);

  const dualLang = style.dualLang;
  const hasSecondary = Boolean(dualLang?.enabled && cue.secondaryText && cue.secondaryText.trim().length > 0);
  let secondaryHtml = "";
  if (hasSecondary && dualLang) {
    const sec = dualLang.secondaryStyle;
    const secDir =
      cue.secondaryDir ?? detectDirectionClient(cue.secondaryText!, sec.direction);
    const secFontSize = Math.round(sec.fontSize * scale);
    const secLineHeight = Math.round(secFontSize * 1.32);
    const secOutlinePx = sec.outlineWidth * scale;
    const secFontStack = `"${sec.fontFamily}", ${FONT_FALLBACK}`;
    const secStrokeCss =
      secOutlinePx > 0.1
        ? `-webkit-text-stroke:${secOutlinePx.toFixed(1)}px ${sec.outlineColor};paint-order:stroke fill;`
        : "";
    const secShadowCss = style.shadowEnabled
      ? `text-shadow:0 ${Math.round(2 * scale)}px ${Math.round(8 * scale)}px rgba(0,0,0,0.8);`
      : "";
    const secInner = formatBidiRunsHtml(cue.secondaryText!, secDir);

    secondaryHtml = `
      <div dir="${secDir}"
           style="display:inline-block;max-width:${maxWidth}px;text-align:center;unicode-bidi:plaintext;font-family:${secFontStack};font-size:${secFontSize}px;line-height:${secLineHeight}px;font-weight:${sec.fontWeight};color:${sec.textColor};${secShadowCss}${secStrokeCss}white-space:pre-wrap;word-break:break-word;letter-spacing:0;">
        ${secInner}
      </div>`;
  }

  const gapPx = hasSecondary && dualLang ? Math.max(0, Math.round(dualLang.gapPx * scale)) : 0;
  const animStyleParts: string[] = [];
  if (alpha < 0.999) {
    animStyleParts.push(`opacity:${Math.max(0, Math.min(1, alpha)).toFixed(3)};`);
  }
  if (Math.abs(scaleFactor - 1) > 0.001) {
    animStyleParts.push(`transform:scale(${scaleFactor.toFixed(3)});transform-origin:center center;`);
  }

  const svg = `
<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">
  <foreignObject x="0" y="0" width="${w}" height="${h}">
    <div xmlns="http://www.w3.org/1999/xhtml"
         style="width:${w}px;height:${h}px;display:flex;align-items:center;justify-content:center;background:transparent;overflow:hidden;margin:0;padding:0;">
      ${svgFontFaceCss ? `<style>${svgFontFaceCss}</style>` : ""}
      <div style="display:flex;flex-direction:column;align-items:center;justify-content:center;gap:${gapPx}px;${animStyleParts.join("")}">
        <div dir="${cue.dir}"
             style="display:inline-block;max-width:${maxWidth}px;text-align:center;unicode-bidi:plaintext;font-family:${fontStack};font-size:${fontSize}px;line-height:${lineHeight}px;font-weight:${style.fontWeight};color:${style.textColor};padding:${padY}px ${padX}px;border-radius:${radius}px;${bgCss}${shadowCss}${strokeCss}white-space:pre-wrap;word-break:break-word;letter-spacing:0;">
          ${innerHtml}
        </div>
        ${secondaryHtml}
      </div>
    </div>
  </foreignObject>
</svg>`.trim();

  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    throw new Error("Failed to acquire 2D canvas context for subtitle rasterization");
  }
  ctx.clearRect(0, 0, w, h);

  const svgUrl = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  try {
    await new Promise<void>((resolve, reject) => {
      const img = new Image();
      img.onload = () => {
        ctx.drawImage(img, 0, 0, w, h);
        resolve();
      };
      img.onerror = (err) => reject(err);
      img.src = svgUrl;
    });
    return canvas.toDataURL("image/png");
  } catch {
    return rasterizeCueCanvasFallback(
      cue,
      style,
      w,
      h,
      scale,
      fontSize,
      lineHeight,
      padX,
      padY,
      radius,
      maxWidth,
      activeWordIndex,
      alpha,
      scaleFactor,
    );
  }
}

function rasterizeCueCanvasFallback(
  cue: SubtitleCue,
  style: SubtitleStyle,
  w: number,
  h: number,
  scale: number,
  fontSize: number,
  lineHeight: number,
  padX: number,
  padY: number,
  radius: number,
  maxWidth: number,
  _activeWordIndex: number | null,
  alpha: number,
  scaleFactor: number,
): string {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d")!;
  ctx.clearRect(0, 0, w, h);
  ctx.save();
  ctx.globalAlpha = Math.max(0, Math.min(1, alpha));
  if (Math.abs(scaleFactor - 1) > 0.001) {
    ctx.translate(w / 2, h / 2);
    ctx.scale(scaleFactor, scaleFactor);
    ctx.translate(-w / 2, -h / 2);
  }

  ctx.direction = cue.dir;
  ctx.font = `${style.fontWeight} ${fontSize}px "${style.fontFamily}", ${FONT_FALLBACK}`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";

  const lines = cue.text.split("\n");
  const measured = lines.map((l) => Math.min(maxWidth, ctx.measureText(l).width));
  const boxW = Math.min(w - 16, Math.max(...measured, 40) + padX * 2);
  const boxH = lines.length * lineHeight + padY * 2;

  const dualLang = style.dualLang;
  const hasSecondary = Boolean(dualLang?.enabled && cue.secondaryText && cue.secondaryText.trim().length > 0);
  const secLines = hasSecondary ? cue.secondaryText!.split("\n") : [];
  const secFontSize = hasSecondary && dualLang ? Math.round(dualLang.secondaryStyle.fontSize * scale) : 0;
  const secLineHeight = Math.round(secFontSize * 1.32);
  const gapPx = hasSecondary && dualLang ? Math.max(0, Math.round(dualLang.gapPx * scale)) : 0;
  const totalBlockH = boxH + (hasSecondary ? gapPx + secLines.length * secLineHeight : 0);

  const bx = (w - boxW) / 2;
  const by = (h - totalBlockH) / 2;

  if (style.bgOpacity > 0.01) {
    ctx.save();
    if (style.shadowEnabled) {
      ctx.shadowColor = "rgba(0,0,0,0.55)";
      ctx.shadowBlur = 18 * scale;
      ctx.shadowOffsetY = 3 * scale;
    }
    ctx.fillStyle = hexToRgba(style.bgColor, style.bgOpacity);
    ctx.beginPath();
    ctx.roundRect(bx, by, boxW, boxH, radius);
    ctx.fill();
    ctx.restore();
  }

  const startY = by + padY + lineHeight / 2;
  lines.forEach((line, i) => {
    const cy = startY + i * lineHeight;
    if (style.outlineWidth > 0.1) {
      ctx.strokeStyle = style.outlineColor;
      ctx.lineWidth = style.outlineWidth * scale * 2;
      ctx.lineJoin = "round";
      ctx.strokeText(line, w / 2, cy, maxWidth);
    }
    ctx.fillStyle = style.textColor;
    ctx.fillText(line, w / 2, cy, maxWidth);
  });

  if (hasSecondary && dualLang) {
    const sec = dualLang.secondaryStyle;
    const secDir = cue.secondaryDir ?? detectDirectionClient(cue.secondaryText!, sec.direction);
    ctx.direction = secDir;
    ctx.font = `${sec.fontWeight} ${secFontSize}px "${sec.fontFamily}", ${FONT_FALLBACK}`;
    const secStartY = by + boxH + gapPx + secLineHeight / 2;
    secLines.forEach((line, i) => {
      const cy = secStartY + i * secLineHeight;
      if (sec.outlineWidth > 0.1) {
        ctx.strokeStyle = sec.outlineColor;
        ctx.lineWidth = sec.outlineWidth * scale * 2;
        ctx.lineJoin = "round";
        ctx.strokeText(line, w / 2, cy, maxWidth);
      }
      ctx.fillStyle = sec.textColor;
      ctx.fillText(line, w / 2, cy, maxWidth);
    });
  }

  ctx.restore();
  return canvas.toDataURL("image/png");
}

function computeDynamicStripHeight(
  cues: SubtitleCue[],
  style: SubtitleStyle,
  videoWidth: number,
  videoHeight: number,
): number {
  const dualEnabled = Boolean(style.dualLang?.enabled);
  const isPop = style.animation === "pop";
  const hasSecondaryText =
    dualEnabled && cues.some((c) => Boolean(c.secondaryText && c.secondaryText.trim().length > 0));
  const maxLines = cues.reduce((max, c) => Math.max(max, c.text.split("\n").length), 1);

  let ratio = 0.24;
  if (dualEnabled || isPop) {
    if (hasSecondaryText && isPop) {
      ratio = 0.36;
    } else if (hasSecondaryText || dualEnabled) {
      ratio = maxLines > 1 ? 0.36 : 0.33;
    } else if (isPop) {
      ratio = maxLines > 1 ? 0.34 : 0.29;
    }
  } else if (maxLines >= 3) {
    ratio = 0.3;
  }

  const scale = Math.max(0.4, videoWidth / 1080);
  const estimatedContentHeight =
    (maxLines * style.lineHeight + style.paddingY * 2 + (hasSecondaryText && style.dualLang ? style.dualLang.gapPx + style.dualLang.secondaryStyle.fontSize * 2.8 : 0)) *
    scale *
    (isPop ? 1.12 : 1.05);

  const desired = Math.max(Math.round(videoHeight * ratio), Math.round(estimatedContentHeight + 24));
  const maxAllowed = Math.round(videoHeight * (dualEnabled || isPop ? 0.36 : 0.3));
  return Math.max(120, Math.min(videoHeight, Math.min(Math.max(Math.round(videoHeight * ratio), desired), Math.max(120, maxAllowed))));
}

/**
 * Generates transparent PNG strips for every cue (or animation / karaoke word steps) plus a blank strip.
 */
export async function generateOverlayStrips(
  cues: SubtitleCue[],
  style: SubtitleStyle,
  videoWidth: number,
  videoHeight: number,
  onProgress?: (pct: number) => void,
  fonts?: FontInfo[],
  svgFontFaceCss?: string,
): Promise<{ stripHeight: number; blankStripBase64: string; strips: OverlayStripInput[] }> {
  if (document.fonts && document.fonts.ready) {
    await document.fonts.ready;
  }

  const activeFamilies = [style.fontFamily, "Vazirmatn"];
  if (style.dualLang?.enabled && style.dualLang.secondaryStyle?.fontFamily) {
    activeFamilies.push(style.dualLang.secondaryStyle.fontFamily);
  }

  const resolvedFontFaceCss =
    svgFontFaceCss !== undefined
      ? svgFontFaceCss
      : fonts && fonts.length > 0
        ? await buildSvgFontFaceCss(activeFamilies, fonts)
        : "";

  const stripHeight = computeDynamicStripHeight(cues, style, videoWidth, videoHeight);
  const blankStripBase64 = renderBlankStrip(videoWidth, stripHeight);
  const strips: OverlayStripInput[] = [];
  let seq = 1;

  const animation = style.animation ?? "none";

  for (let i = 0; i < cues.length; i++) {
    const cue = cues[i];
    if (cue.endMs <= cue.startMs || !cue.text.trim()) {
      onProgress?.(Math.round(((i + 1) / cues.length) * 100));
      continue;
    }

    const wordTokens = resolveCueWordTokens(cue);

    if (animation === "active_word_pill" && wordTokens.length > 0) {
      for (let wi = 0; wi < wordTokens.length; wi++) {
        const w = wordTokens[wi];
        const sMs = Math.max(cue.startMs, w.startMs);
        const eMs =
          wi + 1 < wordTokens.length
            ? Math.min(cue.endMs, Math.max(sMs + 50, wordTokens[wi + 1].startMs))
            : cue.endMs;
        if (eMs <= sMs) continue;
        const pngBase64 = await rasterizeCueStrip(
          cue,
          style,
          videoWidth,
          stripHeight,
          wi,
          wordTokens,
          resolvedFontFaceCss,
          1,
          1,
        );
        strips.push({
          fileName: `sub_${String(seq++).padStart(4, "0")}.png`,
          pngBase64,
          startMs: sMs,
          endMs: eMs,
        });
      }
    } else if (animation === "fade") {
      const steps = buildFadeSteps(cue.startMs, cue.endMs);
      for (const step of steps) {
        if (step.endMs <= step.startMs) continue;
        const pngBase64 = await rasterizeCueStrip(
          cue,
          style,
          videoWidth,
          stripHeight,
          null,
          wordTokens,
          resolvedFontFaceCss,
          step.alpha,
          step.scale,
        );
        strips.push({
          fileName: `sub_${String(seq++).padStart(4, "0")}.png`,
          pngBase64,
          startMs: step.startMs,
          endMs: step.endMs,
        });
      }
    } else if (animation === "pop") {
      const steps = buildPopSteps(cue.startMs, cue.endMs);
      for (const step of steps) {
        if (step.endMs <= step.startMs) continue;
        const pngBase64 = await rasterizeCueStrip(
          cue,
          style,
          videoWidth,
          stripHeight,
          null,
          wordTokens,
          resolvedFontFaceCss,
          step.alpha,
          step.scale,
        );
        strips.push({
          fileName: `sub_${String(seq++).padStart(4, "0")}.png`,
          pngBase64,
          startMs: step.startMs,
          endMs: step.endMs,
        });
      }
    } else if (style.karaokeEnabled && wordTokens.length > 1) {
      for (let wi = 0; wi < wordTokens.length; wi++) {
        const w = wordTokens[wi];
        const sMs = Math.max(cue.startMs, w.startMs);
        const eMs =
          wi + 1 < wordTokens.length
            ? Math.min(cue.endMs, Math.max(sMs + 50, wordTokens[wi + 1].startMs))
            : cue.endMs;
        if (eMs <= sMs) continue;
        const pngBase64 = await rasterizeCueStrip(
          cue,
          style,
          videoWidth,
          stripHeight,
          wi,
          wordTokens,
          resolvedFontFaceCss,
          1,
          1,
        );
        strips.push({
          fileName: `sub_${String(seq++).padStart(4, "0")}.png`,
          pngBase64,
          startMs: sMs,
          endMs: eMs,
        });
      }
    } else {
      const pngBase64 = await rasterizeCueStrip(
        cue,
        style,
        videoWidth,
        stripHeight,
        null,
        wordTokens,
        resolvedFontFaceCss,
        1,
        1,
      );
      strips.push({
        fileName: `sub_${String(seq++).padStart(4, "0")}.png`,
        pngBase64,
        startMs: cue.startMs,
        endMs: cue.endMs,
      });
    }

    onProgress?.(Math.round(((i + 1) / cues.length) * 100));
  }

  return { stripHeight, blankStripBase64, strips };
}
