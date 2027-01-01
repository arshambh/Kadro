import React, { useMemo, useState } from "react";
import { AlertTriangle, FolderOpen, Plus, Save, Trash2 } from "lucide-react";
import type {
  DualLangSettings,
  FontInfo,
  NamedStylePreset,
  SafeAreaGuide,
  SecondarySubtitleStyle,
  StylePresetId,
  SubtitleAnimation,
  SubtitleStyle,
  TextDir,
} from "../types/subtitle";
import { createDefaultDualLang, createStylePreset } from "../types/subtitle";
import type { Translations } from "../i18n/translations";
import { checkFontSupportsPersian } from "../utils/fontRegistry";

interface StyleControlsProps {
  style: SubtitleStyle;
  isVertical: boolean;
  safeArea: SafeAreaGuide;
  forcePngOverlay: boolean;
  rtlMarksInSrt: boolean;
  t: Translations;
  onChange: (next: SubtitleStyle) => void;
  onSafeAreaChange: (guide: SafeAreaGuide) => void;
  onForcePngChange: (force: boolean) => void;
  onRtlMarksChange: (val: boolean) => void;
  fonts?: FontInfo[];
  customPresets?: NamedStylePreset[];
  onImportFont?: () => void;
  onDeleteFont?: (fileName: string) => void;
  onOpenFontsFolder?: () => void;
  onSaveCustomPreset?: (name: string, style: SubtitleStyle) => void;
  onDeleteCustomPreset?: (id: string) => void;
}

interface FontOptionItem {
  family: string;
  label: string;
  bundled: boolean;
  fromDisk: boolean;
}

const FALLBACK_FONT_FAMILIES = ["Vazirmatn", "Inter", "Segoe UI", "Noto Sans Arabic", "Tahoma"];

export const StyleControls: React.FC<StyleControlsProps> = ({
  style,
  isVertical,
  safeArea,
  forcePngOverlay,
  rtlMarksInSrt,
  t,
  onChange,
  onSafeAreaChange,
  onForcePngChange,
  onRtlMarksChange,
  fonts = [],
  customPresets = [],
  onImportFont,
  onDeleteFont,
  onOpenFontsFolder,
  onSaveCustomPreset,
  onDeleteCustomPreset,
}) => {
  const [presetName, setPresetName] = useState("");

  const applyPreset = (preset: StylePresetId) => {
    const next = createStylePreset(preset, isVertical);
    onChange({
      ...next,
      animation: style.animation ?? "none",
      dualLang: style.dualLang ?? null,
    });
  };

  const patch = (partial: Partial<SubtitleStyle>) => {
    onChange({ ...style, ...partial, preset: partial.preset ?? "custom" });
  };

  const dualLang: DualLangSettings = style.dualLang ?? createDefaultDualLang();
  const secStyle = dualLang.secondaryStyle;

  const patchDualLang = (partial: Partial<DualLangSettings>) => {
    patch({
      dualLang: {
        ...dualLang,
        ...partial,
      },
    });
  };

  const patchSecondaryStyle = (partial: Partial<SecondarySubtitleStyle>) => {
    patchDualLang({
      secondaryStyle: {
        ...secStyle,
        ...partial,
      },
    });
  };

  const fontOptions = useMemo<FontOptionItem[]>(() => {
    const byKey = new Map<string, FontOptionItem>();

    // Registered fonts from <app_root>/fonts/
    for (const f of fonts) {
      const key = f.family.trim().toLowerCase();
      if (!key) continue;
      if (!byKey.has(key)) {
        byKey.set(key, {
          family: f.family,
          label: `${f.family} (${f.bundled ? t.bundledFontTag : t.customFontTag})`,
          bundled: f.bundled,
          fromDisk: true,
        });
      }
    }

    // Ensure Vazirmatn and common fallback fonts are available
    for (const fam of FALLBACK_FONT_FAMILIES) {
      const key = fam.toLowerCase();
      if (!byKey.has(key)) {
        byKey.set(key, {
          family: fam,
          label: fam === "Vazirmatn" ? `${fam} (${t.bundledFontTag})` : fam,
          bundled: fam === "Vazirmatn",
          fromDisk: false,
        });
      }
    }

    // Ensure active primary and secondary fonts remain selectable
    for (const activeFam of [style.fontFamily, secStyle.fontFamily]) {
      const clean = activeFam.trim();
      const key = clean.toLowerCase();
      if (clean && !byKey.has(key)) {
        byKey.set(key, {
          family: clean,
          label: clean,
          bundled: false,
          fromDisk: false,
        });
      }
    }

    const list = Array.from(byKey.values());
    list.sort((a, b) => {
      if (a.family.toLowerCase() === "vazirmatn") return -1;
      if (b.family.toLowerCase() === "vazirmatn") return 1;
      if (a.fromDisk !== b.fromDisk) return a.fromDisk ? -1 : 1;
      return a.family.localeCompare(b.family);
    });
    return list;
  }, [fonts, style.fontFamily, secStyle.fontFamily, t.bundledFontTag, t.customFontTag]);

  const selectedDeletableFont = useMemo(() => {
    const targetKey = style.fontFamily.trim().toLowerCase();
    const matches = fonts.filter(
      (f) => !f.bundled && f.family.trim().toLowerCase() === targetKey,
    );
    if (matches.length === 0) return null;
    return matches.find((f) => f.weight === style.fontWeight) ?? matches[0];
  }, [fonts, style.fontFamily, style.fontWeight]);

  const primarySupportsPersian = useMemo(
    () => checkFontSupportsPersian(style.fontFamily, fonts),
    [style.fontFamily, fonts],
  );

  const secondarySupportsPersian = useMemo(
    () =>
      dualLang.enabled
        ? checkFontSupportsPersian(secStyle.fontFamily, fonts)
        : true,
    [dualLang.enabled, secStyle.fontFamily, fonts],
  );

  const handleSavePreset = () => {
    const clean = presetName.trim();
    if (!clean || !onSaveCustomPreset) return;
    onSaveCustomPreset(clean, style);
    setPresetName("");
  };

  return (
    <div>
      <div className="style-section">
        <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
          {t.stylePreset}
        </div>
        <div className="style-grid-2">
          <button
            type="button"
            className={style.preset === "reels_pill" ? "active" : ""}
            onClick={() => applyPreset("reels_pill")}
          >
            {t.presetReelsPill}
          </button>
          <button
            type="button"
            className={style.preset === "classic_outline" ? "active" : ""}
            onClick={() => applyPreset("classic_outline")}
          >
            {t.presetClassicOutline}
          </button>
          <button
            type="button"
            className={style.preset === "karaoke_highlight" ? "active" : ""}
            onClick={() => applyPreset("karaoke_highlight")}
          >
            {t.presetKaraoke}
          </button>
          <button
            type="button"
            className={style.preset === "custom" ? "active" : ""}
            onClick={() => patch({ preset: "custom" })}
          >
            {t.presetCustom}
          </button>
        </div>

        <div style={{ marginTop: 4, display: "flex", flexDirection: "column", gap: 6 }}>
          <div className="style-label" style={{ fontWeight: 600 }}>
            {t.customPresetsHeading}
          </div>
          {customPresets.length > 0 && (
            <div className="custom-presets-list">
              {customPresets.map((preset) => (
                <div key={preset.id} className="preset-chip">
                  <button
                    type="button"
                    className="preset-chip-btn"
                    onClick={() => onChange({ ...preset.style })}
                  >
                    {preset.name}
                  </button>
                  {onDeleteCustomPreset && (
                    <button
                      type="button"
                      className="preset-chip-del"
                      title={t.deletePresetTitle}
                      onClick={() => onDeleteCustomPreset(preset.id)}
                    >
                      <Trash2 size={12} />
                    </button>
                  )}
                </div>
              ))}
            </div>
          )}
          {onSaveCustomPreset && (
            <div className="preset-save-row">
              <input
                type="text"
                value={presetName}
                placeholder={t.presetNamePlaceholder}
                onChange={(e) => setPresetName(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    handleSavePreset();
                  }
                }}
              />
              <button
                type="button"
                className="font-action-btn"
                disabled={!presetName.trim()}
                onClick={handleSavePreset}
              >
                <Save size={12} /> {t.savePresetBtn}
              </button>
            </div>
          )}
        </div>
      </div>

      <div className="style-section">
        <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
          {t.typographyDir}
        </div>
        <div className="style-row">
          <span className="style-label">{t.font}</span>
          <select
            value={style.fontFamily}
            onChange={(e) => patch({ fontFamily: e.target.value })}
            style={{ width: 165 }}
          >
            {fontOptions.map((opt) => (
              <option key={opt.family} value={opt.family}>
                {opt.label}
              </option>
            ))}
          </select>
        </div>
        <div className="font-selector-row">
          {onImportFont && (
            <button type="button" className="font-action-btn" onClick={onImportFont}>
              <Plus size={12} /> {t.addFont}
            </button>
          )}
          {selectedDeletableFont && onDeleteFont && (
            <button
              type="button"
              className="font-action-btn danger"
              onClick={() => onDeleteFont(selectedDeletableFont.fileName)}
            >
              <Trash2 size={12} /> {t.deleteFont}
            </button>
          )}
          {onOpenFontsFolder && (
            <button type="button" className="font-action-btn" onClick={onOpenFontsFolder}>
              <FolderOpen size={12} /> {t.openFontsFolder}
            </button>
          )}
        </div>

        {!primarySupportsPersian && (
          <div className="glyph-warning-pill" role="alert">
            <AlertTriangle size={14} style={{ flexShrink: 0, marginTop: 1 }} />
            <span>{t.missingPersianGlyphsWarning}</span>
          </div>
        )}

        <div className="style-row">
          <span className="style-label">{t.direction}</span>
          <select
            value={style.direction}
            onChange={(e) => patch({ direction: e.target.value as TextDir })}
            style={{ width: 150 }}
          >
            <option value="auto">{t.dirAuto}</option>
            <option value="rtl">{t.dirRtl}</option>
            <option value="ltr">{t.dirLtr}</option>
          </select>
        </div>
        <div className="slider-row">
          <div className="style-row">
            <span className="style-label">{t.fontSizeAt1080}</span>
            <span>{Math.round(style.fontSize)}px</span>
          </div>
          <input
            type="range"
            min={24}
            max={88}
            value={style.fontSize}
            onChange={(e) => {
              const size = Number(e.target.value);
              patch({ fontSize: size, lineHeight: Math.round(size * 1.38) });
            }}
          />
        </div>
        <div className="style-row">
          <span className="style-label">{t.weight}</span>
          <select
            value={style.fontWeight}
            onChange={(e) => patch({ fontWeight: Number(e.target.value) })}
            style={{ width: 140 }}
          >
            <option value={400}>{t.weightRegular}</option>
            <option value={600}>{t.weightSemiBold}</option>
            <option value={700}>{t.weightBold}</option>
          </select>
        </div>
        <div className="style-row">
          <span className="style-label">{t.animationLabel}</span>
          <select
            value={style.animation ?? "none"}
            onChange={(e) => patch({ animation: e.target.value as SubtitleAnimation })}
            style={{ width: 150 }}
          >
            <option value="none">{t.animNone}</option>
            <option value="active_word_pill">{t.animActiveWordPill}</option>
            <option value="fade">{t.animFade}</option>
            <option value="pop">{t.animPop}</option>
          </select>
        </div>
      </div>

      <div className="style-section">
        <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
          {t.colorsAndPill}
        </div>
        <div className="style-row">
          <span className="style-label">{t.textColor}</span>
          <input
            type="color"
            value={style.textColor}
            onChange={(e) => patch({ textColor: e.target.value })}
          />
        </div>
        <div className="style-row">
          <span className="style-label">{t.karaokeAccent}</span>
          <input
            type="color"
            value={style.highlightColor}
            onChange={(e) => patch({ highlightColor: e.target.value })}
          />
        </div>
        <div className="style-row">
          <span className="style-label">{t.pillBackground}</span>
          <input
            type="color"
            value={style.bgColor}
            onChange={(e) => patch({ bgColor: e.target.value })}
          />
        </div>
        <div className="slider-row">
          <div className="style-row">
            <span className="style-label">{t.pillOpacity}</span>
            <span>{Math.round(style.bgOpacity * 100)}%</span>
          </div>
          <input
            type="range"
            min={0}
            max={100}
            value={Math.round(style.bgOpacity * 100)}
            onChange={(e) => patch({ bgOpacity: Number(e.target.value) / 100 })}
          />
        </div>
        <div className="slider-row">
          <div className="style-row">
            <span className="style-label">{t.cornerRadius}</span>
            <span>{Math.round(style.borderRadius)}px</span>
          </div>
          <input
            type="range"
            min={0}
            max={48}
            value={style.borderRadius}
            onChange={(e) => patch({ borderRadius: Number(e.target.value) })}
          />
        </div>
        <div className="slider-row">
          <div className="style-row">
            <span className="style-label">{t.outlineWidth}</span>
            <span>{style.outlineWidth.toFixed(1)}px</span>
          </div>
          <input
            type="range"
            min={0}
            max={8}
            step={0.5}
            value={style.outlineWidth}
            onChange={(e) => patch({ outlineWidth: Number(e.target.value) })}
          />
        </div>
      </div>

      <div className="style-section">
        <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
          {t.positionSafeArea}
        </div>
        <div className="slider-row">
          <div className="style-row">
            <span className="style-label">{t.verticalPosY}</span>
            <span>{Math.round(style.yPercent)}%</span>
          </div>
          <input
            type="range"
            min={10}
            max={94}
            value={style.yPercent}
            onChange={(e) => patch({ yPercent: Number(e.target.value) })}
          />
        </div>
        <div className="style-row">
          <span className="style-label">{t.safeAreaGuide}</span>
          <select
            value={safeArea}
            onChange={(e) => onSafeAreaChange(e.target.value as SafeAreaGuide)}
            style={{ width: 130 }}
          >
            <option value="none">{t.safeAreaOff}</option>
            <option value="reels">Instagram Reels</option>
            <option value="shorts">YouTube Shorts</option>
            <option value="tiktok">TikTok</option>
          </select>
        </div>
        <label className="style-row" style={{ cursor: "pointer" }}>
          <span className="style-label">{t.dropShadow}</span>
          <input
            type="checkbox"
            checked={style.shadowEnabled}
            onChange={(e) => patch({ shadowEnabled: e.target.checked })}
          />
        </label>
        <label className="style-row" style={{ cursor: "pointer" }}>
          <span className="style-label">{t.karaokeHighlight}</span>
          <input
            type="checkbox"
            checked={style.karaokeEnabled}
            onChange={(e) => patch({ karaokeEnabled: e.target.checked })}
          />
        </label>
      </div>

      <div className="style-section">
        <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
          {t.dualLangHeading}
        </div>
        <label className="style-row" style={{ cursor: "pointer" }}>
          <span className="style-label">{t.enableDualLang}</span>
          <input
            type="checkbox"
            checked={dualLang.enabled}
            onChange={(e) => patchDualLang({ enabled: e.target.checked })}
          />
        </label>

        {dualLang.enabled && (
          <div className="dual-lang-panel">
            <div className="style-row">
              <span className="style-label">{t.secondaryFont}</span>
              <select
                value={secStyle.fontFamily}
                onChange={(e) => patchSecondaryStyle({ fontFamily: e.target.value })}
                style={{ width: 150 }}
              >
                {fontOptions.map((opt) => (
                  <option key={opt.family} value={opt.family}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </div>

            {!secondarySupportsPersian && (
              <div className="glyph-warning-pill" role="alert">
                <AlertTriangle size={14} style={{ flexShrink: 0, marginTop: 1 }} />
                <span>{t.missingPersianGlyphsWarning}</span>
              </div>
            )}

            <div className="slider-row">
              <div className="style-row">
                <span className="style-label">{t.secondarySize}</span>
                <span>{Math.round(secStyle.fontSize)}px</span>
              </div>
              <input
                type="range"
                min={16}
                max={72}
                value={secStyle.fontSize}
                onChange={(e) => patchSecondaryStyle({ fontSize: Number(e.target.value) })}
              />
            </div>

            <div className="style-row">
              <span className="style-label">{t.weight}</span>
              <select
                value={secStyle.fontWeight}
                onChange={(e) => patchSecondaryStyle({ fontWeight: Number(e.target.value) })}
                style={{ width: 135 }}
              >
                <option value={400}>{t.weightRegular}</option>
                <option value={600}>{t.weightSemiBold}</option>
                <option value={700}>{t.weightBold}</option>
              </select>
            </div>

            <div className="style-row">
              <span className="style-label">{t.secondaryColor}</span>
              <input
                type="color"
                value={secStyle.textColor}
                onChange={(e) => patchSecondaryStyle({ textColor: e.target.value })}
              />
            </div>

            <div className="slider-row">
              <div className="style-row">
                <span className="style-label">{t.secondaryOutline}</span>
                <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                  <span>{secStyle.outlineWidth.toFixed(1)}px</span>
                  <input
                    type="color"
                    value={secStyle.outlineColor}
                    onChange={(e) => patchSecondaryStyle({ outlineColor: e.target.value })}
                  />
                </div>
              </div>
              <input
                type="range"
                min={0}
                max={8}
                step={0.5}
                value={secStyle.outlineWidth}
                onChange={(e) => patchSecondaryStyle({ outlineWidth: Number(e.target.value) })}
              />
            </div>

            <div className="style-row">
              <span className="style-label">{t.secondaryDirection}</span>
              <select
                value={secStyle.direction}
                onChange={(e) => patchSecondaryStyle({ direction: e.target.value as TextDir })}
                style={{ width: 135 }}
              >
                <option value="auto">{t.dirAuto}</option>
                <option value="rtl">{t.dirRtl}</option>
                <option value="ltr">{t.dirLtr}</option>
              </select>
            </div>

            <div className="slider-row">
              <div className="style-row">
                <span className="style-label">{t.dualLangGap}</span>
                <span>{Math.round(dualLang.gapPx)}px</span>
              </div>
              <input
                type="range"
                min={0}
                max={32}
                value={dualLang.gapPx}
                onChange={(e) => patchDualLang({ gapPx: Number(e.target.value) })}
              />
            </div>
          </div>
        )}
      </div>

      <div className="style-section">
        <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
          {t.outputOptions}
        </div>
        <label className="style-row" style={{ cursor: "pointer" }}>
          <span className="style-label">{t.forcePngFallback}</span>
          <input
            type="checkbox"
            checked={forcePngOverlay}
            onChange={(e) => onForcePngChange(e.target.checked)}
          />
        </label>
        <label className="style-row" style={{ cursor: "pointer" }}>
          <span className="style-label">{t.rtlMarksSrt}</span>
          <input
            type="checkbox"
            checked={rtlMarksInSrt}
            onChange={(e) => onRtlMarksChange(e.target.checked)}
          />
        </label>
      </div>
    </div>
  );
};
