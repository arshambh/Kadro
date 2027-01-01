import { invoke } from "@tauri-apps/api/core";
import type { FontInfo } from "../types/subtitle";

interface CachedFaceEntry {
  key: string;
  weightSpec: string;
  face: FontFace;
}

const dataUriCache = new Map<string, string>();
const inFlightLoads = new Map<string, Promise<string>>();
const registeredFaces = new Map<string, CachedFaceEntry>();
const persianProbeCache = new Map<string, boolean>();

function makeFontKey(family: string, fileName: string): string {
  return `${family}::${fileName}`;
}

function getMimeType(font: FontInfo): string {
  const fmt = font.format.toLowerCase();
  const lowerName = font.fileName.toLowerCase();
  if (fmt === "opentype" || lowerName.endsWith(".otf")) {
    return "font/otf";
  }
  if (fmt === "woff2" || lowerName.endsWith(".woff2")) {
    return "font/woff2";
  }
  return "font/ttf";
}

function getCssFormat(font: FontInfo): string {
  const fmt = font.format.toLowerCase();
  const lowerName = font.fileName.toLowerCase();
  if (fmt === "opentype" || lowerName.endsWith(".otf")) {
    return "opentype";
  }
  if (fmt === "woff2" || lowerName.endsWith(".woff2")) {
    return "woff2";
  }
  return "truetype";
}

function buildFamilyFileCounts(fonts: FontInfo[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const font of fonts) {
    const normalized = font.family.trim().toLowerCase();
    counts.set(normalized, (counts.get(normalized) ?? 0) + 1);
  }
  return counts;
}

function resolveWeightSpec(font: FontInfo, familyCounts: Map<string, number>): string {
  const count = familyCounts.get(font.family.trim().toLowerCase()) ?? 1;
  if (!font.bundled && count === 1) {
    return "100 900";
  }
  return String(font.weight || 400);
}

async function getOrLoadFontDataUri(font: FontInfo): Promise<string> {
  const key = makeFontKey(font.family, font.fileName);
  const cached = dataUriCache.get(key);
  if (cached) {
    return cached;
  }

  const pending = inFlightLoads.get(key);
  if (pending) {
    return pending;
  }

  const loadPromise = invoke<string>("read_font_base64", { fileName: font.fileName })
    .then((base64) => {
      const clean = base64.trim();
      const mime = getMimeType(font);
      const dataUri = clean.startsWith("data:") ? clean : `data:${mime};base64,${clean}`;
      dataUriCache.set(key, dataUri);
      return dataUri;
    })
    .finally(() => {
      inFlightLoads.delete(key);
    });

  inFlightLoads.set(key, loadPromise);
  return loadPromise;
}

function escapeCssQuoted(value: string): string {
  return value.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
}

/**
 * Loads font bytes via Tauri backend (`read_font_base64`), caches base64 data URIs,
 * and registers each FontFace into `document.fonts`.
 * Single-file user font families are registered with weight `"100 900"` so 400/600/700 match cleanly.
 */
export async function registerFontsFromBackend(fonts: FontInfo[]): Promise<void> {
  if (typeof document === "undefined" || typeof FontFace === "undefined") {
    return;
  }

  const familyCounts = buildFamilyFileCounts(fonts);
  const activeKeys = new Set(fonts.map((f) => makeFontKey(f.family, f.fileName)));

  // Remove faces that were deleted from disk
  for (const [key, entry] of registeredFaces.entries()) {
    if (!activeKeys.has(key)) {
      try {
        document.fonts.delete(entry.face);
      } catch {
        // Ignore deletion errors
      }
      registeredFaces.delete(key);
      dataUriCache.delete(key);
    }
  }

  await Promise.all(
    fonts.map(async (font) => {
      const key = makeFontKey(font.family, font.fileName);
      const weightSpec = resolveWeightSpec(font, familyCounts);
      const existing = registeredFaces.get(key);
      if (existing && existing.weightSpec === weightSpec) {
        return;
      }

      if (existing) {
        try {
          document.fonts.delete(existing.face);
        } catch {
          // Ignore deletion errors
        }
        registeredFaces.delete(key);
      }

      try {
        const dataUri = await getOrLoadFontDataUri(font);
        const face = new FontFace(font.family, `url("${dataUri}")`, {
          weight: weightSpec,
          style: "normal",
        });
        document.fonts.add(face);
        await face.load();
        registeredFaces.set(key, { key, weightSpec, face });
      } catch (err) {
        console.warn(`Failed to register font ${font.family} (${font.fileName}):`, err);
      }
    }),
  );

  persianProbeCache.clear();
}

/**
 * Generates `@font-face` CSS rules ONLY for the requested active families
 * (e.g., primary family, secondary family, and `"Vazirmatn"`), avoiding embedding unused fonts.
 */
export async function buildSvgFontFaceCss(
  families: string[],
  fonts: FontInfo[],
): Promise<string> {
  const requested = new Set(
    families.map((f) => f.trim().toLowerCase()).filter((f) => f.length > 0),
  );
  if (requested.size === 0 || fonts.length === 0) {
    return "";
  }

  const familyCounts = buildFamilyFileCounts(fonts);
  const matchedFonts: FontInfo[] = [];
  const seenKeys = new Set<string>();

  for (const font of fonts) {
    if (!requested.has(font.family.trim().toLowerCase())) {
      continue;
    }
    const key = makeFontKey(font.family, font.fileName);
    if (seenKeys.has(key)) {
      continue;
    }
    seenKeys.add(key);
    matchedFonts.push(font);
  }

  if (matchedFonts.length === 0) {
    return "";
  }

  const rules = await Promise.all(
    matchedFonts.map(async (font) => {
      try {
        const dataUri = await getOrLoadFontDataUri(font);
        const weight = resolveWeightSpec(font, familyCounts);
        const format = getCssFormat(font);
        return `@font-face { font-family: "${escapeCssQuoted(font.family)}"; src: url("${dataUri}") format("${format}"); font-weight: ${weight}; font-style: normal; }`;
      } catch (err) {
        console.warn(`Failed to embed SVG font ${font.family} (${font.fileName}):`, err);
        return "";
      }
    }),
  );

  return rules.filter(Boolean).join("\n");
}

function probePersianViaCanvas(fontFamily: string): boolean {
  if (typeof document === "undefined") {
    return false;
  }

  const cleanFamily = fontFamily.trim();
  if (!cleanFamily) {
    return false;
  }

  const cached = persianProbeCache.get(cleanFamily.toLowerCase());
  if (cached !== undefined) {
    return cached;
  }

  const canvas = document.createElement("canvas");
  canvas.width = 280;
  canvas.height = 80;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) {
    return false;
  }

  const sample = "پگچژکی";
  const renderPixels = (stack: string): Uint8ClampedArray => {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = "#ffffff";
    ctx.font = `48px ${stack}`;
    ctx.textBaseline = "middle";
    ctx.textAlign = "center";
    ctx.fillText(sample, canvas.width / 2, canvas.height / 2);
    return ctx.getImageData(0, 0, canvas.width, canvas.height).data;
  };

  const quoted = `"${escapeCssQuoted(cleanFamily)}"`;
  const targetSerif = renderPixels(`${quoted}, serif`);
  const fallbackSerif = renderPixels("serif");
  const targetMono = renderPixels(`${quoted}, monospace`);
  const fallbackMono = renderPixels("monospace");

  let hasInk = false;
  let differsFromSerif = false;
  let differsFromMono = false;

  for (let i = 3; i < targetSerif.length; i += 4) {
    if (targetSerif[i] > 0) {
      hasInk = true;
    }
    if (Math.abs(targetSerif[i] - fallbackSerif[i]) > 8) {
      differsFromSerif = true;
    }
    if (Math.abs(targetMono[i] - fallbackMono[i]) > 8) {
      differsFromMono = true;
    }
    if (hasInk && (differsFromSerif || differsFromMono)) {
      break;
    }
  }

  const supported = hasInk && (differsFromSerif || differsFromMono);
  persianProbeCache.set(cleanFamily.toLowerCase(), supported);
  return supported;
}

/**
 * Checks whether `fontFamily` supports Persian/Arabic glyphs.
 * Uses backend SFNT metadata first, with a secondary Canvas pixel differential probe
 * on `"پگچژکی"` against `serif`/`monospace` fallback (important for `.woff2` fonts).
 */
export function checkFontSupportsPersian(fontFamily: string, fonts: FontInfo[]): boolean {
  const normalized = fontFamily.trim().toLowerCase();
  if (!normalized) {
    return false;
  }
  if (normalized === "vazirmatn") {
    return true;
  }

  const matching = fonts.filter((f) => f.family.trim().toLowerCase() === normalized);
  if (matching.length > 0) {
    if (matching.some((f) => f.supportsPersianArabic)) {
      return true;
    }
    return probePersianViaCanvas(fontFamily);
  }

  return probePersianViaCanvas(fontFamily);
}
