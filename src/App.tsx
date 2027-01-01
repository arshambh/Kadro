import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  AlertTriangle,
  Cpu,
  Download,
  FileText,
  FileUp,
  Film,
  FolderKanban,
  FolderOpen,
  Globe,
  Layers,
  RefreshCw,
  ScrollText,
  Settings2,
  Sparkles,
  Subtitles,
  Upload,
} from "lucide-react";
import { BatchQueueModal } from "./components/BatchQueueModal";
import { DropZone } from "./components/DropZone";
import { LogPanel } from "./components/LogPanel";
import { ModelManager } from "./components/ModelManager";
import { generateOverlayStrips } from "./components/OverlayRasterizer";
import { PreTranscribeModal, type MissingModelItem } from "./components/PreTranscribeModal";
import { PreviewPlayer } from "./components/PreviewPlayer";
import { ProgressBar } from "./components/ProgressBar";
import { ProjectsModal } from "./components/ProjectsModal";
import { StyleControls } from "./components/StyleControls";
import { SubtitleEditor } from "./components/SubtitleEditor";
import { UpdateModal } from "./components/UpdateModal";
import { WaveformTimeline } from "./components/WaveformTimeline";
import { getTranslations, type UiLanguage } from "./i18n/translations";
import type {
  AppPathsInfo,
  AppSettings,
  BatchActionMode,
  BatchItemState,
  BatchQueueItem,
  CustomQualityMode,
  ExportFormat,
  FfmpegStatus,
  FontInfo,
  LogEntry,
  MediaInfo,
  ModelPackInfo,
  NamedStylePreset,
  PortableFolderKind,
  ProgressEvent,
  ProjectState,
  ProjectSummary,
  QualityPreset,
  QualitySettings,
  RenderMode,
  RenderResult,
  SafeAreaGuide,
  SegmentConfig,
  SizeEstimate,
  SubtitleCue,
  SubtitleStyle,
  TranscribeResult,
  UpdateCheckResult,
  WaveformData,
  WordTiming,
} from "./types/subtitle";
import {
  createDefaultDualLang,
  createDefaultQuality,
  createStylePreset,
  LANGUAGE_OPTIONS,
  type LanguageOption,
} from "./types/subtitle";
import { checkFontSupportsPersian, registerFontsFromBackend } from "./utils/fontRegistry";

const MEDIA_EXTENSIONS = new Set([
  "mp4",
  "mkv",
  "mov",
  "webm",
  "avi",
  "mp3",
  "wav",
  "m4a",
  "flac",
  "ogg",
  "aac",
  "m4v",
]);
const SUBTITLE_EXTENSIONS = new Set(["srt", "vtt", "ass"]);
const FONT_EXTENSIONS = new Set(["ttf", "otf", "woff2"]);
const MAX_UNDO_HISTORY = 100;

function getFileExtension(path: string): string {
  const idx = path.lastIndexOf(".");
  if (idx < 0) return "";
  return path.slice(idx + 1).trim().toLowerCase();
}

function getFileNameFromPath(path: string): string {
  const parts = path.split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

function getStemFromName(name: string): string {
  return name.replace(/\.[^.]+$/, "") || "subtitles";
}

function parseContextPhrases(raw: string): string[] {
  return raw
    .split(/[,\n\r]+/)
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
}

function fontFamilyUsesWoff2(family: string, fontList: FontInfo[]): boolean {
  const target = family.trim().toLowerCase();
  if (!target) return false;
  return fontList.some(
    (f) => f.family.trim().toLowerCase() === target && f.format.toLowerCase() === "woff2",
  );
}

function resolveEffectiveRenderMode(
  mode: RenderMode,
  styleObj: SubtitleStyle,
  ffStatus: FfmpegStatus | null,
  forcePng: boolean,
  fontList: FontInfo[],
): RenderMode {
  if (mode === "softsub") return "softsub";
  const primaryWoff2 = fontFamilyUsesWoff2(styleObj.fontFamily, fontList);
  const secondaryWoff2 = Boolean(
    styleObj.dualLang?.enabled &&
      fontFamilyUsesWoff2(styleObj.dualLang.secondaryStyle.fontFamily, fontList),
  );
  const mustUsePngOverlay =
    forcePng ||
    !ffStatus?.hasLibass ||
    styleObj.animation === "active_word_pill" ||
    primaryWoff2 ||
    secondaryWoff2;

  if (mode === "hardsub_auto" && mustUsePngOverlay) {
    return "hardsub_png_overlay";
  }
  return mode;
}

function buildSegmentConfig(
  langCode: string,
  isVertical: boolean,
  direction: SubtitleStyle["direction"],
): SegmentConfig {
  const isCjk = ["zh", "ja", "yue"].includes(langCode);
  return {
    preset: isVertical ? "reels" : "landscape",
    maxChars: isCjk ? (isVertical ? 16 : 24) : isVertical ? 32 : 48,
    maxLines: 2,
    minDurationMs: isVertical ? 700 : 1000,
    maxDurationMs: isVertical ? 2800 : 5000,
    pauseSplitMs: isVertical ? 350 : 400,
    direction,
  };
}

function findMissingModelsForLang(
  langOpt: LanguageOption,
  packList: ModelPackInfo[],
): MissingModelItem[] {
  const missing: MissingModelItem[] = [];
  const seen = new Set<string>();

  const checkPack = (
    predicate: (m: ModelPackInfo) => boolean,
    fallbackFileName: string,
    fallbackDisplay: string,
    fallbackSizeMb: number,
  ) => {
    const found = packList.find(predicate);
    const fileName = found?.fileName ?? fallbackFileName;
    if (seen.has(fileName)) return;
    if (!found || !found.installed) {
      seen.add(fileName);
      missing.push({
        fileName,
        displayName: found?.displayName ?? fallbackDisplay,
        sizeMb: found?.approxMb ?? fallbackSizeMb,
      });
    }
  };

  checkPack(
    (m) => m.localName === "silero_vad.onnx" || m.fileName === "silero_vad.onnx.gz",
    "silero_vad.onnx.gz",
    "Silero VAD (Required)",
    1.2,
  );

  checkPack(
    (m) =>
      m.fileName === langOpt.packFile ||
      m.localName === langOpt.packFile.replace(/\.gz$/, ""),
    langOpt.packFile,
    langOpt.label,
    32.0,
  );

  if (langOpt.code === "auto") {
    checkPack(
      (m) => m.localName === "tinylid.bin" || m.fileName === "tinylid.bin.gz",
      "tinylid.bin.gz",
      "TinyLID (Auto Language Detection)",
      4.4,
    );
  }

  return missing;
}

export default function App() {
  const [uiLang, setUiLang] = useState<UiLanguage>("fa");
  const t = getTranslations(uiLang);

  const [appPaths, setAppPaths] = useState<AppPathsInfo | null>(null);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [ffmpegStatus, setFfmpegStatus] = useState<FfmpegStatus | null>(null);
  const [models, setModels] = useState<ModelPackInfo[]>([]);
  const [modelsDir, setModelsDir] = useState("");
  const [fonts, setFonts] = useState<FontInfo[]>([]);
  const [showModels, setShowModels] = useState(false);

  const [updates, setUpdates] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [showUpdates, setShowUpdates] = useState(false);
  const [updateBannerDismissed, setUpdateBannerDismissed] = useState(false);

  const [media, setMedia] = useState<MediaInfo | null>(null);
  const [previewFrameUrl, setPreviewFrameUrl] = useState<string | null>(null);
  const [waveform, setWaveform] = useState<WaveformData | null>(null);
  const [waveformLoading, setWaveformLoading] = useState(false);
  const [currentTimeMs, setCurrentTimeMs] = useState(0);
  const [activeCueIndex, setActiveCueIndex] = useState<number | null>(null);

  const [selectedLangIdx, setSelectedLangIdx] = useState(0);
  const [rawWords, setRawWords] = useState<WordTiming[]>([]);
  const [cues, setCues] = useState<SubtitleCue[]>([]);
  const [detectedLang, setDetectedLang] = useState<string | null>(null);
  const [importedSubtitleStem, setImportedSubtitleStem] = useState<string | null>(null);

  // Undo / Redo stacks
  const [undoStack, setUndoStack] = useState<SubtitleCue[][]>([]);
  const [redoStack, setRedoStack] = useState<SubtitleCue[][]>([]);
  const cuesRef = useRef<SubtitleCue[]>(cues);
  cuesRef.current = cues;
  const lastCommittedCuesRef = useRef<SubtitleCue[]>(cues);

  // Context biasing
  const [contextBiasingText, setContextBiasingText] = useState("");

  // Style & Render state
  const [style, setStyle] = useState<SubtitleStyle>(createStylePreset("reels_pill", true));
  const [safeArea, setSafeArea] = useState<SafeAreaGuide>("none");
  const [forcePngOverlay, setForcePngOverlay] = useState(false);
  const [rtlMarksInSrt, setRtlMarksInSrt] = useState(false);
  const [renderMode, setRenderMode] = useState<RenderMode>("hardsub_auto");
  const [hwEncoder, setHwEncoder] = useState<string>("");
  const [quality, setQuality] = useState<QualitySettings>(createDefaultQuality);
  const [sizeEstimate, setSizeEstimate] = useState<SizeEstimate | null>(null);

  // Projects & Auto-Save
  const [currentProjectId, setCurrentProjectId] = useState<string>(() => `proj-${Date.now()}`);
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [showProjects, setShowProjects] = useState(false);

  // Pre-Transcription modal
  const [pendingPreTranscribe, setPendingPreTranscribe] = useState<{
    kind: "single" | "batch";
    missingModels: MissingModelItem[];
  } | null>(null);
  const [downloadingMissing, setDownloadingMissing] = useState(false);

  // Batch Queue
  const [showBatchQueue, setShowBatchQueue] = useState(false);
  const [batchItems, setBatchItems] = useState<BatchQueueItem[]>([]);
  const [batchOutputDir, setBatchOutputDir] = useState<string | null>(null);
  const [batchActionMode, setBatchActionMode] = useState<BatchActionMode>("transcribe_and_render");
  const [batchRunning, setBatchRunning] = useState(false);
  const batchCancelledRef = useRef(false);

  // Drag & drop state
  const [isDraggingFile, setIsDraggingFile] = useState(false);

  // Activity & logging
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<ProgressEvent | null>(null);
  const [banner, setBanner] = useState<{ kind: "error" | "success" | "info"; text: string } | null>(
    null,
  );
  const [restartRequired, setRestartRequired] = useState(false);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [logFilePath, setLogFilePath] = useState("");
  const [showLogs, setShowLogs] = useState(false);

  const migrationNotifiedRef = useRef(false);
  const showBatchQueueRef = useRef(showBatchQueue);
  showBatchQueueRef.current = showBatchQueue;
  const busyRef = useRef(busy);
  busyRef.current = busy;

  useEffect(() => {
    document.documentElement.lang = uiLang;
    document.documentElement.dir = uiLang === "fa" ? "rtl" : "ltr";
  }, [uiLang]);

  const clientLog = useCallback(
    (level: "INFO" | "WARN" | "ERROR", scope: string, message: string, detail?: string) => {
      invoke("append_client_log", {
        level,
        scope,
        message,
        detail: detail ?? null,
      }).catch(() => {});
    },
    [],
  );

  const resetCuesWithHistory = useCallback((nextCues: SubtitleCue[]) => {
    lastCommittedCuesRef.current = nextCues;
    setUndoStack([]);
    setRedoStack([]);
    setCues(nextCues);
  }, []);

  const handleCuesChange = useCallback((next: SubtitleCue[], commitUndo = false) => {
    if (commitUndo) {
      const prevSnapshot = lastCommittedCuesRef.current;
      if (prevSnapshot !== next) {
        setUndoStack((prev) => [...prev.slice(-(MAX_UNDO_HISTORY - 1)), prevSnapshot]);
        setRedoStack([]);
      }
      lastCommittedCuesRef.current = next;
    }
    setCues(next);
  }, []);

  const handleCommitUndoSnapshot = useCallback(() => {
    const current = cuesRef.current;
    const prevSnapshot = lastCommittedCuesRef.current;
    if (current !== prevSnapshot) {
      setUndoStack((prev) => [...prev.slice(-(MAX_UNDO_HISTORY - 1)), prevSnapshot]);
      setRedoStack([]);
      lastCommittedCuesRef.current = current;
    }
  }, []);

  const handleCommitCueTiming = useCallback((next: SubtitleCue[]) => {
    const prevSnapshot = lastCommittedCuesRef.current;
    if (prevSnapshot !== next) {
      setUndoStack((prev) => [...prev.slice(-(MAX_UNDO_HISTORY - 1)), prevSnapshot]);
      setRedoStack([]);
    }
    lastCommittedCuesRef.current = next;
    setCues(next);
  }, []);

  const handleUndo = useCallback(() => {
    const current = cuesRef.current;
    if (current !== lastCommittedCuesRef.current) {
      const target = lastCommittedCuesRef.current;
      setRedoStack((prev) => [...prev.slice(-(MAX_UNDO_HISTORY - 1)), current]);
      setCues(target);
      return;
    }
    setUndoStack((prev) => {
      if (prev.length === 0) return prev;
      const target = prev[prev.length - 1];
      setRedoStack((r) => [...r.slice(-(MAX_UNDO_HISTORY - 1)), current]);
      lastCommittedCuesRef.current = target;
      setCues(target);
      return prev.slice(0, -1);
    });
  }, []);

  const handleRedo = useCallback(() => {
    setRedoStack((prev) => {
      if (prev.length === 0) return prev;
      const target = prev[prev.length - 1];
      setUndoStack((u) => [...u.slice(-(MAX_UNDO_HISTORY - 1)), cuesRef.current]);
      lastCommittedCuesRef.current = target;
      setCues(target);
      return prev.slice(0, -1);
    });
  }, []);

  // Global Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      const active = document.activeElement;
      const tag = active?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
        return;
      }
      const key = e.key.toLowerCase();
      if (key === "z" && !e.shiftKey) {
        if (undoStack.length > 0 || cuesRef.current !== lastCommittedCuesRef.current) {
          e.preventDefault();
          handleUndo();
        }
      } else if (key === "y" || (key === "z" && e.shiftKey)) {
        if (redoStack.length > 0) {
          e.preventDefault();
          handleRedo();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handleUndo, handleRedo, undoStack.length, redoStack.length]);

  const refreshFonts = useCallback(async () => {
    const loadedFonts = await invoke<FontInfo[]>("list_fonts");
    setFonts(loadedFonts);
    await registerFontsFromBackend(loadedFonts);
    return loadedFonts;
  }, []);

  const refreshSystem = useCallback(async () => {
    try {
      const [paths, s, ff, m, dir, loadedFonts, queue] = await Promise.all([
        invoke<AppPathsInfo>("get_app_paths"),
        invoke<AppSettings>("get_settings"),
        invoke<FfmpegStatus>("check_ffmpeg_status"),
        invoke<ModelPackInfo[]>("list_model_packs"),
        invoke<string>("get_models_dir_path"),
        invoke<FontInfo[]>("list_fonts"),
        invoke<BatchQueueItem[]>("batch_get_queue"),
      ]);
      setAppPaths(paths);
      setSettings(s);
      setFfmpegStatus(ff);
      setModels(m);
      setModelsDir(dir);
      setFonts(loadedFonts);
      setBatchItems(queue);
      registerFontsFromBackend(loadedFonts).catch((err) =>
        clientLog("WARN", "fonts", "Font registration warning", String(err)),
      );

      setStyle(s.defaultStyle);
      setForcePngOverlay(s.forcePngOverlay);
      setRtlMarksInSrt(s.rtlMarksInSrt);
      if (s.defaultQuality) {
        setQuality(s.defaultQuality);
      }
      if (s.contextPhrases) {
        setContextBiasingText(s.contextPhrases.join(", "));
      }
      if (s.uiLanguage === "en" || s.uiLanguage === "fa") {
        setUiLang(s.uiLanguage);
      }

      if (
        !migrationNotifiedRef.current &&
        paths.migrationReport &&
        (paths.migrationReport.settingsCopied || paths.migrationReport.modelsCopied.length > 0)
      ) {
        migrationNotifiedRef.current = true;
        const lang = s.uiLanguage === "en" ? "en" : "fa";
        setBanner({
          kind: "info",
          text: getTranslations(lang).legacyMigratedMsg(
            paths.migrationReport.settingsCopied,
            paths.migrationReport.modelsCopied.length,
          ),
        });
      }
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  }, [clientLog]);

  const runUpdateCheck = useCallback(
    async (manual = false) => {
      setCheckingUpdates(true);
      try {
        const res = await invoke<UpdateCheckResult>("check_for_updates");
        setUpdates(res);
        if (manual) {
          setUpdateBannerDismissed(false);
          if (!res.hasAnyAction) {
            setBanner({ kind: "success", text: getTranslations(uiLang).allUpToDate });
          }
        }
      } catch (e) {
        clientLog("WARN", "updater", "Update check failed", String(e));
      } finally {
        setCheckingUpdates(false);
      }
    },
    [clientLog, uiLang],
  );

  useEffect(() => {
    refreshSystem();
    invoke<LogEntry[]>("get_logs")
      .then((initial) => setLogs(initial))
      .catch(() => {});
    invoke<string | null>("get_log_file_path")
      .then((p) => setLogFilePath(p ?? ""))
      .catch(() => {});

    const unlistenProgress = listen<ProgressEvent>("job-progress", (ev) => {
      setProgress(ev.payload);
    });
    const unlistenLog = listen<LogEntry>("app-log", (ev) => {
      setLogs((prev) => {
        const next = [...prev, ev.payload];
        return next.length > 1000 ? next.slice(next.length - 1000) : next;
      });
    });

    const timer = window.setTimeout(() => {
      runUpdateCheck(false);
    }, 900);

    return () => {
      window.clearTimeout(timer);
      unlistenProgress.then((u) => u());
      unlistenLog.then((u) => u());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const persistSettings = useCallback(
    async (partial: Partial<AppSettings>) => {
      if (!settings) return;
      const next = { ...settings, ...partial };
      setSettings(next);
      if (appPaths && !appPaths.writable) {
        return;
      }
      try {
        await invoke("save_settings", { settings: next });
      } catch (e) {
        clientLog("WARN", "settings", "Failed to save settings", String(e));
      }
    },
    [settings, appPaths, clientLog],
  );

  const openFolder = useCallback(async (kind: PortableFolderKind) => {
    try {
      await invoke("open_folder_in_explorer", { kind });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  }, []);

  const toggleUiLanguage = async () => {
    const nextLang: UiLanguage = uiLang === "fa" ? "en" : "fa";
    setUiLang(nextLang);
    await persistSettings({ uiLanguage: nextLang });
  };

  const fetchMediaExtras = useCallback(
    async (info: MediaInfo) => {
      if (info.hasVideo) {
        invoke<string>("extract_preview_frame", {
          filePath: info.path,
          timeMs: Math.min(1000, Math.round(info.durationMs * 0.2)),
        })
          .then((frame) => setPreviewFrameUrl(frame))
          .catch(() => setPreviewFrameUrl(null));
      } else {
        setPreviewFrameUrl(null);
      }

      setWaveformLoading(true);
      setWaveform(null);
      invoke<WaveformData>("extract_waveform", {
        filePath: info.path,
        buckets: 400,
      })
        .then((wf) => setWaveform(wf))
        .catch((e) => {
          clientLog("WARN", "waveform", "Waveform extraction failed", String(e));
          setWaveform(null);
        })
        .finally(() => setWaveformLoading(false));
    },
    [clientLog],
  );

  const loadMediaFromPath = useCallback(
    async (filePath: string) => {
      try {
        const info = await invoke<MediaInfo>("inspect_media_file", { filePath });
        setMedia(info);
        resetCuesWithHistory([]);
        setRawWords([]);
        setDetectedLang(null);
        setImportedSubtitleStem(null);
        setCurrentTimeMs(0);
        setBanner(null);
        setCurrentProjectId(`proj-${Date.now()}`);

        const isVertical = info.displayHeight >= info.displayWidth;
        setStyle((prev) => ({
          ...prev,
          yPercent: isVertical ? 80 : 86,
        }));

        await fetchMediaExtras(info);
      } catch (e) {
        setBanner({ kind: "error", text: String(e) });
        setShowLogs(true);
      }
    },
    [fetchMediaExtras, resetCuesWithHistory],
  );

  const pickMediaFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Media Files",
            extensions: [
              "mp4",
              "mkv",
              "mov",
              "webm",
              "avi",
              "mp3",
              "wav",
              "m4a",
              "flac",
              "ogg",
              "aac",
              "m4v",
            ],
          },
        ],
      });
      if (!selected || typeof selected !== "string") return;
      await loadMediaFromPath(selected);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    }
  };

  const importSubtitleFromPath = useCallback(
    async (filePath: string) => {
      try {
        const imported = await invoke<SubtitleCue[]>("import_subtitle_file", {
          filePath,
          direction: style.direction,
        });
        const fileName = getFileNameFromPath(filePath);
        resetCuesWithHistory(imported);
        setRawWords([]);
        setImportedSubtitleStem(getStemFromName(fileName));
        if (!media) {
          setCurrentProjectId(`proj-${Date.now()}`);
        }
        setBanner({
          kind: "success",
          text: t.importedSubtitlesMsg(imported.length, fileName),
        });
      } catch (e) {
        setBanner({ kind: "error", text: String(e) });
        setShowLogs(true);
      }
    },
    [media, resetCuesWithHistory, style.direction, t],
  );

  const pickAndImportSubtitle = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "Subtitles", extensions: ["srt", "vtt", "ass"] }],
      });
      if (!selected || typeof selected !== "string") return;
      await importSubtitleFromPath(selected);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const pickAndImportSecondarySubtitle = async () => {
    if (cues.length === 0) return;
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "Subtitles", extensions: ["srt", "vtt", "ass"] }],
      });
      if (!selected || typeof selected !== "string") return;
      const merged = await invoke<SubtitleCue[]>("import_secondary_subtitle_file", {
        filePath: selected,
        primaryCues: cues,
        direction: style.dualLang?.secondaryStyle.direction ?? "auto",
      });
      handleCuesChange(merged, true);
      if (!style.dualLang?.enabled) {
        const nextStyle: SubtitleStyle = {
          ...style,
          dualLang: { ...(style.dualLang ?? createDefaultDualLang()), enabled: true },
        };
        setStyle(nextStyle);
        persistSettings({ defaultStyle: nextStyle });
      }
      const matchedCount = merged.filter(
        (c) => c.secondaryText && c.secondaryText.trim().length > 0,
      ).length;
      setBanner({
        kind: "success",
        text: t.importedSecondaryMsg(matchedCount, getFileNameFromPath(selected)),
      });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    }
  };

  const importFontFromPath = useCallback(
    async (sourcePath: string, selectImported = true) => {
      try {
        const info = await invoke<FontInfo>("import_font", { sourcePath });
        await refreshFonts();
        if (selectImported) {
          const nextStyle: SubtitleStyle = {
            ...style,
            fontFamily: info.family,
            preset: "custom",
          };
          setStyle(nextStyle);
          await persistSettings({ defaultStyle: nextStyle });
        }
        setBanner({ kind: "success", text: t.fontImportedMsg(info.family) });
      } catch (e) {
        setBanner({ kind: "error", text: String(e) });
        setShowLogs(true);
      }
    },
    [persistSettings, refreshFonts, style, t],
  );

  const handleImportFont = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "Fonts", extensions: ["ttf", "otf", "woff2"] }],
      });
      if (!selected || typeof selected !== "string") return;
      await importFontFromPath(selected, true);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const handleDeleteFont = async (fileName: string) => {
    try {
      const removed = fonts.find((f) => f.fileName === fileName);
      await invoke("delete_font", { fileName });
      const updated = await refreshFonts();
      if (removed) {
        const removedFamLower = removed.family.trim().toLowerCase();
        const stillExists = updated.some(
          (f) => f.family.trim().toLowerCase() === removedFamLower,
        );
        if (!stillExists) {
          let nextStyle = style;
          let changed = false;
          if (style.fontFamily.trim().toLowerCase() === removedFamLower) {
            nextStyle = { ...nextStyle, fontFamily: "Vazirmatn" };
            changed = true;
          }
          if (
            nextStyle.dualLang?.secondaryStyle.fontFamily.trim().toLowerCase() ===
            removedFamLower
          ) {
            nextStyle = {
              ...nextStyle,
              dualLang: {
                ...nextStyle.dualLang,
                secondaryStyle: {
                  ...nextStyle.dualLang.secondaryStyle,
                  fontFamily: "Inter",
                },
              },
            };
            changed = true;
          }
          if (changed) {
            setStyle(nextStyle);
            await persistSettings({ defaultStyle: nextStyle });
          }
        }
      }
      setBanner({ kind: "success", text: t.fontDeletedMsg(fileName) });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const handleSaveCustomPreset = async (name: string, presetStyle: SubtitleStyle) => {
    const newPreset: NamedStylePreset = {
      id: `preset-${Date.now()}`,
      name,
      style: { ...presetStyle, preset: "custom" },
    };
    const nextPresets = [...(settings?.customStylePresets ?? []), newPreset];
    await persistSettings({ customStylePresets: nextPresets });
  };

  const handleDeleteCustomPreset = async (id: string) => {
    const nextPresets = (settings?.customStylePresets ?? []).filter((p) => p.id !== id);
    await persistSettings({ customStylePresets: nextPresets });
  };

  // Batch queue helpers
  const enqueueBatchFiles = useCallback(
    async (paths: string[]) => {
      if (paths.length === 0) return;
      try {
        const updated = await invoke<BatchQueueItem[]>("batch_add_items", {
          paths,
          outputDir: batchOutputDir,
          action: batchActionMode,
        });
        setBatchItems(updated);
      } catch (e) {
        setBanner({ kind: "error", text: String(e) });
      }
    },
    [batchActionMode, batchOutputDir],
  );

  // Native Tauri v2 Drag & Drop
  useEffect(() => {
    const win = getCurrentWebviewWindow();
    const unlistenPromise = win.onDragDropEvent(async (event) => {
      const payload = event.payload;
      if (payload.type === "enter" || payload.type === "over") {
        setIsDraggingFile(true);
        return;
      }
      if (payload.type === "leave") {
        setIsDraggingFile(false);
        return;
      }
      if (payload.type === "drop") {
        setIsDraggingFile(false);
        if (busyRef.current) return;

        const paths = payload.paths ?? [];
        if (paths.length === 0) return;

        const fontPaths: string[] = [];
        const subtitlePaths: string[] = [];
        const mediaPaths: string[] = [];

        for (const p of paths) {
          const ext = getFileExtension(p);
          if (FONT_EXTENSIONS.has(ext)) {
            fontPaths.push(p);
          } else if (SUBTITLE_EXTENSIONS.has(ext)) {
            subtitlePaths.push(p);
          } else if (MEDIA_EXTENSIONS.has(ext)) {
            mediaPaths.push(p);
          }
        }

        if (fontPaths.length > 0) {
          for (let i = 0; i < fontPaths.length; i++) {
            await importFontFromPath(fontPaths[i], i === fontPaths.length - 1);
          }
        }

        if (subtitlePaths.length > 0) {
          await importSubtitleFromPath(subtitlePaths[0]);
        }

        if (mediaPaths.length > 0) {
          if (showBatchQueueRef.current || mediaPaths.length >= 2) {
            await enqueueBatchFiles(mediaPaths);
            setShowBatchQueue(true);
          } else {
            await loadMediaFromPath(mediaPaths[0]);
          }
        }
      }
    });

    return () => {
      unlistenPromise.then((u) => u());
    };
  }, [enqueueBatchFiles, importFontFromPath, importSubtitleFromPath, loadMediaFromPath]);

  const requestPreviewFrame = async (ms: number) => {
    if (!media || !media.hasVideo) return;
    try {
      const frame = await invoke<string>("extract_preview_frame", {
        filePath: media.path,
        timeMs: ms,
      });
      setPreviewFrameUrl(frame);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const executeTranscribe = async () => {
    if (!media) return;
    const langOpt = LANGUAGE_OPTIONS[selectedLangIdx] ?? LANGUAGE_OPTIONS[0];
    const isVertical = media.hasVideo && media.displayHeight >= media.displayWidth;
    const segmentConfig = buildSegmentConfig(langOpt.code, isVertical, style.direction);
    const contextPhrases = parseContextPhrases(contextBiasingText);

    persistSettings({ contextPhrases });

    setBusy(true);
    setBanner(null);
    setProgress({ stage: "extract", percent: 5, message: t.startingTranscribe, detail: null });

    try {
      const res = await invoke<TranscribeResult>("transcribe_media", {
        request: {
          inputPath: media.path,
          language: langOpt.code,
          packFile: langOpt.packFile,
          beam: 4,
          segmentConfig,
          contextPhrases,
          contextScore: null,
        },
      });
      setRawWords(res.rawWords);
      resetCuesWithHistory(res.cues);
      setDetectedLang(
        res.languageConfidence !== null
          ? `${res.detectedLanguage} (${Math.round(res.languageConfidence * 100)}%)`
          : res.detectedLanguage,
      );
      setBanner({
        kind: "success",
        text: t.transcribedMsg(res.cues.length, res.detectedLanguage),
      });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const runTranscribe = async () => {
    if (!media) return;
    const langOpt = LANGUAGE_OPTIONS[selectedLangIdx] ?? LANGUAGE_OPTIONS[0];
    const currentModels =
      models.length > 0 ? models : await invoke<ModelPackInfo[]>("list_model_packs");
    const missing = findMissingModelsForLang(langOpt, currentModels);
    if (missing.length > 0) {
      setPendingPreTranscribe({ kind: "single", missingModels: missing });
      return;
    }
    await executeTranscribe();
  };

  const executeBatchQueue = async () => {
    batchCancelledRef.current = false;
    setBatchRunning(true);
    setBusy(true);
    setBanner(null);

    const langOpt = LANGUAGE_OPTIONS[selectedLangIdx] ?? LANGUAGE_OPTIONS[0];
    const contextPhrases = parseContextPhrases(contextBiasingText);
    persistSettings({ contextPhrases });

    try {
      while (!batchCancelledRef.current) {
        const queue = await invoke<BatchQueueItem[]>("batch_get_queue");
        setBatchItems(queue);
        const nextItem = queue.find((item) => item.status === "pending");
        if (!nextItem) break;

        const updateItemStatus = async (
          status: BatchItemState,
          progressPct: number,
          message: string | null,
          error: string | null = null,
        ) => {
          const updated = await invoke<BatchQueueItem[]>("batch_update_item_status", {
            id: nextItem.id,
            status,
            progressPct,
            message,
            error,
          });
          setBatchItems(updated);
        };

        try {
          if (batchCancelledRef.current) break;

          await updateItemStatus("inspecting", 5, nextItem.fileName);
          const info = await invoke<MediaInfo>("inspect_media_file", {
            filePath: nextItem.inputPath,
          });

          if (batchCancelledRef.current) {
            await updateItemStatus("cancelled", 0, null);
            break;
          }

          await updateItemStatus("transcribing", 15, langOpt.label);
          const isVertical = info.hasVideo && info.displayHeight >= info.displayWidth;
          const segmentConfig = buildSegmentConfig(langOpt.code, isVertical, style.direction);
          const txRes = await invoke<TranscribeResult>("transcribe_media", {
            request: {
              inputPath: nextItem.inputPath,
              language: langOpt.code,
              packFile: langOpt.packFile,
              beam: 4,
              segmentConfig,
              contextPhrases,
              contextScore: null,
            },
          });

          if (batchCancelledRef.current) {
            await updateItemStatus("cancelled", 0, null);
            break;
          }

          if (nextItem.action === "transcribe_and_srt") {
            const outSrt =
              nextItem.outputPath ?? `${nextItem.inputPath.replace(/\.[^.]+$/, "")}.srt`;
            await invoke("export_subtitle_file", {
              path: outSrt,
              format: "srt",
              cues: txRes.cues,
              style,
              videoWidth: info.displayWidth || 1080,
              videoHeight: info.displayHeight || 1920,
              rtlMarksInSrt,
            });
            await updateItemStatus("done", 100, t.exportedMsg("SRT", outSrt));
          } else {
            if (!info.hasVideo) {
              throw new Error("Selected file has no video stream for rendering.");
            }
            const effectiveMode = resolveEffectiveRenderMode(
              renderMode,
              style,
              ffmpegStatus,
              forcePngOverlay,
              fonts,
            );

            let stripsPayload: {
              stripHeight: number | null;
              strips: { fileName: string; pngBase64: string; startMs: number; endMs: number }[] | null;
              blankStripBase64: string | null;
            } = { stripHeight: null, strips: null, blankStripBase64: null };

            if (effectiveMode === "hardsub_png_overlay") {
              await updateItemStatus("rasterizing", 55, t.rasterizingStrips);
              const generated = await generateOverlayStrips(
                txRes.cues,
                style,
                info.displayWidth || 1080,
                info.displayHeight || 1920,
                undefined,
                fonts,
              );
              stripsPayload = {
                stripHeight: generated.stripHeight,
                strips: generated.strips,
                blankStripBase64: generated.blankStripBase64,
              };
            }

            if (batchCancelledRef.current) {
              await updateItemStatus("cancelled", 0, null);
              break;
            }

            await updateItemStatus("rendering", 75, effectiveMode);
            const res = await invoke<RenderResult>("render_video_subtitles", {
              request: {
                inputPath: nextItem.inputPath,
                outputPath: nextItem.outputPath,
                mode: effectiveMode,
                cues: txRes.cues,
                style,
                hwEncoder: hwEncoder || null,
                quality,
                stripHeight: stripsPayload.stripHeight,
                strips: stripsPayload.strips,
                blankStripBase64: stripsPayload.blankStripBase64,
                rtlMarksInSrt,
                primaryFontSupportsPersian: checkFontSupportsPersian(style.fontFamily, fonts),
                secondaryFontSupportsPersian: style.dualLang?.enabled
                  ? checkFontSupportsPersian(style.dualLang.secondaryStyle.fontFamily, fonts)
                  : true,
              },
            });

            await updateItemStatus(
              "done",
              100,
              t.renderedMsg(res.strategyUsed, res.encoderUsed, res.outputPath),
            );
          }
        } catch (err) {
          const msg = String(err);
          if (batchCancelledRef.current || msg.toLowerCase().includes("cancel")) {
            await updateItemStatus("cancelled", 0, null, null);
            break;
          }
          await updateItemStatus("error", 0, null, msg);
        }
      }
    } finally {
      const latest = await invoke<BatchQueueItem[]>("batch_get_queue").catch(() => []);
      setBatchItems(latest);
      setBatchRunning(false);
      setBusy(false);
      setProgress(null);
    }
  };

  const handleStartBatch = async () => {
    const langOpt = LANGUAGE_OPTIONS[selectedLangIdx] ?? LANGUAGE_OPTIONS[0];
    const currentModels =
      models.length > 0 ? models : await invoke<ModelPackInfo[]>("list_model_packs");
    const missing = findMissingModelsForLang(langOpt, currentModels);
    if (missing.length > 0) {
      setPendingPreTranscribe({ kind: "batch", missingModels: missing });
      return;
    }
    await executeBatchQueue();
  };

  const handleConfirmPreTranscribeDownload = async () => {
    if (!pendingPreTranscribe) return;
    const actionKind = pendingPreTranscribe.kind;
    const toDownload = pendingPreTranscribe.missingModels;

    setDownloadingMissing(true);
    setBusy(true);
    setBanner(null);

    try {
      for (const item of toDownload) {
        await invoke("download_model", { fileName: item.fileName });
      }
      await refreshSystem();
      setPendingPreTranscribe(null);
      setDownloadingMissing(false);
      setBusy(false);
      setProgress(null);

      if (actionKind === "single") {
        await executeTranscribe();
      } else {
        await executeBatchQueue();
      }
    } catch (e) {
      setDownloadingMissing(false);
      setBusy(false);
      setProgress(null);
      setPendingPreTranscribe(null);
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    }
  };

  const exportSubtitle = async (format: ExportFormat) => {
    if (cues.length === 0) return;
    try {
      const stem = media
        ? getStemFromName(media.fileName)
        : importedSubtitleStem || "subtitles";
      const outPath = await save({
        defaultPath: `${stem}.${format}`,
        filters: [{ name: format.toUpperCase(), extensions: [format] }],
      });
      if (!outPath) return;

      await invoke("export_subtitle_file", {
        path: outPath,
        format,
        cues,
        style,
        videoWidth: media?.displayWidth || 1080,
        videoHeight: media?.displayHeight || 1920,
        rtlMarksInSrt,
      });
      setBanner({ kind: "success", text: t.exportedMsg(format.toUpperCase(), outPath) });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const runRender = async () => {
    if (!media || !media.hasVideo || cues.length === 0) return;

    const effectiveMode = resolveEffectiveRenderMode(
      renderMode,
      style,
      ffmpegStatus,
      forcePngOverlay,
      fonts,
    );

    const stem = getStemFromName(media.fileName);
    const outPath = await save({
      defaultPath: `${stem}_sub.mp4`,
      filters: [{ name: "Video", extensions: ["mp4", "mkv", "mov"] }],
    });
    if (!outPath) return;

    setBusy(true);
    setBanner(null);

    try {
      let stripsPayload: {
        stripHeight: number | null;
        strips: { fileName: string; pngBase64: string; startMs: number; endMs: number }[] | null;
        blankStripBase64: string | null;
      } = { stripHeight: null, strips: null, blankStripBase64: null };

      if (effectiveMode === "hardsub_png_overlay") {
        clientLog(
          "INFO",
          "rasterize",
          `Rasterizing ${cues.length} subtitle cues via WebView canvas`,
        );
        setProgress({
          stage: "rasterize",
          percent: 0,
          message: t.rasterizingStrips,
          detail: null,
        });
        const generated = await generateOverlayStrips(
          cues,
          style,
          media.displayWidth || 1080,
          media.displayHeight || 1920,
          (pct) => {
            setProgress({
              stage: "rasterize",
              percent: pct,
              message: t.rasterizingStrips,
              detail: `${pct}%`,
            });
          },
          fonts,
        );
        clientLog(
          "INFO",
          "rasterize",
          `Generated ${generated.strips.length} PNG strip(s) (stripHeight=${generated.stripHeight})`,
        );
        stripsPayload = {
          stripHeight: generated.stripHeight,
          strips: generated.strips,
          blankStripBase64: generated.blankStripBase64,
        };
      }

      const res = await invoke<RenderResult>("render_video_subtitles", {
        request: {
          inputPath: media.path,
          outputPath: outPath,
          mode: effectiveMode,
          cues,
          style,
          hwEncoder: hwEncoder || null,
          quality,
          stripHeight: stripsPayload.stripHeight,
          strips: stripsPayload.strips,
          blankStripBase64: stripsPayload.blankStripBase64,
          rtlMarksInSrt,
          primaryFontSupportsPersian: checkFontSupportsPersian(style.fontFamily, fonts),
          secondaryFontSupportsPersian: style.dualLang?.enabled
            ? checkFontSupportsPersian(style.dualLang.secondaryStyle.fontFamily, fonts)
            : true,
        },
      });

      setBanner({
        kind: "success",
        text: t.renderedMsg(res.strategyUsed, res.encoderUsed, res.outputPath),
      });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  // Output Size Estimation
  useEffect(() => {
    if (!media || !media.hasVideo) {
      setSizeEstimate(null);
      return;
    }
    let cancelled = false;
    const effectiveMode = resolveEffectiveRenderMode(
      renderMode,
      style,
      ffmpegStatus,
      forcePngOverlay,
      fonts,
    );
    invoke<SizeEstimate>("estimate_render_size", {
      durationMs: media.durationMs,
      width: media.displayWidth || media.width || 1080,
      height: media.displayHeight || media.height || 1920,
      fps: media.fps || 30,
      quality,
      audioBitrateKbps: media.audioBitrateKbps ?? null,
      sourceSizeBytes: media.fileSizeBytes ?? null,
      mode: effectiveMode,
    })
      .then((est) => {
        if (!cancelled) setSizeEstimate(est);
      })
      .catch(() => {
        if (!cancelled) setSizeEstimate(null);
      });
    return () => {
      cancelled = true;
    };
  }, [media, quality, renderMode, style, ffmpegStatus, forcePngOverlay, fonts]);

  // Project Auto-Save (debounced ~1500ms)
  useEffect(() => {
    if (cues.length === 0) return;
    if (appPaths && !appPaths.writable) return;

    const timer = window.setTimeout(() => {
      const project: ProjectState = {
        id: currentProjectId,
        name: media?.fileName ?? importedSubtitleStem ?? "Untitled Subtitles",
        mediaPath: media?.path ?? null,
        mediaFileName: media?.fileName ?? null,
        detectedLanguage: detectedLang,
        updatedAtMs: Date.now(),
        cues,
        rawWords,
        style,
        quality,
        contextPhrases: parseContextPhrases(contextBiasingText),
      };
      invoke("save_project", { project }).catch((e) =>
        clientLog("WARN", "projects", "Auto-save failed", String(e)),
      );
    }, 1500);

    return () => window.clearTimeout(timer);
  }, [
    appPaths,
    clientLog,
    contextBiasingText,
    cues,
    currentProjectId,
    detectedLang,
    importedSubtitleStem,
    media,
    quality,
    rawWords,
    style,
  ]);

  const openProjectsModal = async () => {
    try {
      const list = await invoke<ProjectSummary[]>("list_projects");
      setProjects(list);
      setShowProjects(true);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const handleLoadProject = async (id: string) => {
    try {
      const proj = await invoke<ProjectState>("load_project", { id });
      setCurrentProjectId(proj.id);
      resetCuesWithHistory(proj.cues);
      setRawWords(proj.rawWords ?? []);
      setDetectedLang(proj.detectedLanguage ?? null);
      setStyle(proj.style);
      if (proj.quality) {
        setQuality(proj.quality);
      }
      setContextBiasingText((proj.contextPhrases ?? []).join(", "));
      setCurrentTimeMs(0);

      if (proj.mediaPath) {
        try {
          const info = await invoke<MediaInfo>("inspect_media_file", {
            filePath: proj.mediaPath,
          });
          setMedia(info);
          setImportedSubtitleStem(null);
          await fetchMediaExtras(info);
        } catch (mediaErr) {
          setMedia(null);
          setWaveform(null);
          setPreviewFrameUrl(null);
          setImportedSubtitleStem(getStemFromName(proj.name));
          clientLog(
            "WARN",
            "projects",
            "Project media file could not be loaded; opened in subtitle-only mode",
            String(mediaErr),
          );
        }
      } else {
        setMedia(null);
        setWaveform(null);
        setPreviewFrameUrl(null);
        setImportedSubtitleStem(getStemFromName(proj.name));
      }
      setShowProjects(false);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const handleDeleteProject = async (id: string) => {
    try {
      await invoke("delete_project", { id });
      const list = await invoke<ProjectSummary[]>("list_projects");
      setProjects(list);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const handleDownloadModel = async (fileName: string) => {
    setBusy(true);
    setBanner(null);
    try {
      await invoke("download_model", { fileName });
      await refreshSystem();
      await runUpdateCheck(false);
      setBanner({ kind: "success", text: t.downloadedMsg(fileName) });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleDownloadFfmpeg = async () => {
    setBusy(true);
    setBanner(null);
    try {
      const tag = await invoke<string>("download_ffmpeg_bundle");
      await refreshSystem();
      await runUpdateCheck(false);
      setBanner({ kind: "success", text: t.ffmpegInstalledMsg(tag) });
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleDownloadTinyasr = async () => {
    setBusy(true);
    setBanner(null);
    try {
      const tag = await invoke<string>("download_tinyasr_bundle");
      await runUpdateCheck(false);
      setRestartRequired(true);
      setBanner({ kind: "success", text: t.tinyasrUpdatedMsg(tag) });
      if (typeof Notification !== "undefined" && Notification.permission === "granted") {
        new Notification("Kadro", { body: t.tinyasrUpdatedMsg(tag) });
      }
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
      setShowLogs(true);
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const handleRestartApp = async () => {
    await invoke("restart_app");
  };

  const handleDeleteModel = async (fileName: string) => {
    try {
      await invoke("delete_model", { fileName });
      await refreshSystem();
      await runUpdateCheck(false);
    } catch (e) {
      setBanner({ kind: "error", text: String(e) });
    }
  };

  const handleCancel = async () => {
    if (batchRunning) {
      batchCancelledRef.current = true;
      await invoke("batch_cancel_pending").catch(() => {});
    }
    await invoke("cancel_active_job");
  };

  const handleClearLogs = async () => {
    await invoke("clear_logs");
    setLogs([]);
  };

  const handleResegment = async () => {
    if (rawWords.length === 0 || !media) return;
    const isVertical = media.hasVideo && media.displayHeight >= media.displayWidth;
    const langOpt = LANGUAGE_OPTIONS[selectedLangIdx] ?? LANGUAGE_OPTIONS[0];
    const next = await invoke<SubtitleCue[]>("resegment_words", {
      words: rawWords,
      config: buildSegmentConfig(langOpt.code, isVertical, style.direction),
      lang: langOpt.code,
    });
    handleCuesChange(next, true);
  };

  const errorLogCount = logs.filter((l) => l.level === "ERROR").length;
  const isVertical = media ? media.displayHeight >= media.displayWidth : true;
  const effectiveRenderBadgePng = useMemo(() => {
    const resolved = resolveEffectiveRenderMode(
      renderMode,
      style,
      ffmpegStatus,
      forcePngOverlay,
      fonts,
    );
    return resolved === "hardsub_png_overlay" || !ffmpegStatus?.hasLibass || forcePngOverlay;
  }, [renderMode, style, ffmpegStatus, forcePngOverlay, fonts]);

  const activeCueId = useMemo(() => {
    if (activeCueIndex === null) return null;
    const cue = cues[activeCueIndex];
    return cue ? String(cue.index) : null;
  }, [activeCueIndex, cues]);

  const canUndo = undoStack.length > 0 || cues !== lastCommittedCuesRef.current;
  const canRedo = redoStack.length > 0;
  const targetSizeMb = quality.targetSizeMb ?? 50;

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <div className="brand-dot">TS</div>
          <span>{t.appTitle}</span>
          <span className={`badge ${ffmpegStatus?.found ? "ok" : "err"}`}>
            {ffmpegStatus?.found ? t.ffmpegOk : t.ffmpegMissing}
          </span>
          {ffmpegStatus?.found && (
            <span className={`badge ${!effectiveRenderBadgePng ? "ok" : "warn"}`}>
              {!effectiveRenderBadgePng ? t.libassBadge : t.pngOverlayRtl}
            </span>
          )}
        </div>

        <div className="topbar-group">
          <select
            value={selectedLangIdx}
            onChange={(e) => setSelectedLangIdx(Number(e.target.value))}
            disabled={busy}
            style={{ maxWidth: 205 }}
          >
            {LANGUAGE_OPTIONS.map((opt, idx) => (
              <option key={`${opt.code}-${opt.packFile}-${idx}`} value={idx}>
                {opt.label}
              </option>
            ))}
          </select>

          <button type="button" onClick={pickMediaFile} disabled={busy}>
            <FolderOpen size={14} /> {t.open}
          </button>
          <button type="button" onClick={pickAndImportSubtitle} disabled={busy}>
            <FileUp size={14} /> {t.importSubtitles}
          </button>
          <button
            type="button"
            className="primary"
            onClick={runTranscribe}
            disabled={!media || busy}
          >
            <Sparkles size={14} /> {t.transcribe}
          </button>
          <button type="button" onClick={openProjectsModal} disabled={busy}>
            <FolderKanban size={14} /> {t.projectsBtn}
          </button>
          <button
            type="button"
            onClick={async () => {
              const queue = await invoke<BatchQueueItem[]>("batch_get_queue").catch(() => []);
              setBatchItems(queue);
              setShowBatchQueue(true);
            }}
          >
            <Layers size={14} /> {t.batchQueueBtn}
            {batchItems.length > 0 && (
              <span className="badge" style={{ padding: "1px 5px", fontSize: 10 }}>
                {batchItems.length}
              </span>
            )}
          </button>
          <button type="button" onClick={() => setShowModels(true)}>
            <Settings2 size={14} /> {t.models}
          </button>
          <button
            type="button"
            className={updates?.hasAnyAction ? "active" : ""}
            onClick={() => {
              setShowUpdates(true);
              if (!updates) runUpdateCheck(true);
            }}
          >
            <RefreshCw size={14} /> {t.updates}
            {updates?.hasAnyAction && (
              <span className="badge warn" style={{ padding: "1px 5px", fontSize: 10 }}>
                !
              </span>
            )}
          </button>
          <button
            type="button"
            className={showLogs ? "active" : ""}
            onClick={() => setShowLogs((v) => !v)}
          >
            <ScrollText size={14} /> {t.logs}
            {errorLogCount > 0 ? (
              <span className="badge err" style={{ padding: "1px 6px", fontSize: 10 }}>
                {errorLogCount}
              </span>
            ) : (
              <span className="badge" style={{ padding: "1px 6px", fontSize: 10 }}>
                {logs.length}
              </span>
            )}
          </button>
          {showLogs && (
            <button
              type="button"
              onClick={() => openFolder("logs")}
              title={t.openLogsFolder}
            >
              <FolderOpen size={13} /> {t.openLogsFolder}
            </button>
          )}
          <button
            type="button"
            onClick={toggleUiLanguage}
            title="Switch UI Language / تغییر زبان برنامه"
          >
            <Globe size={14} /> {t.langToggleText}
          </button>
        </div>
      </header>

      {appPaths && !appPaths.writable && (
        <div className="readonly-banner" role="alert">
          <span style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <AlertTriangle size={16} style={{ flexShrink: 0 }} />
            <span>{t.readOnlyBanner}</span>
          </span>
          <button type="button" onClick={() => openFolder("app_root")}>
            <FolderOpen size={13} /> {t.openFolder}
          </button>
        </div>
      )}

      {updates?.hasAnyAction && !updateBannerDismissed && !showUpdates && (
        <div className="toast-banner info">
          <span>{t.updatesBannerTitle}</span>
          <div style={{ display: "flex", gap: 6 }}>
            <button
              type="button"
              className="primary"
              style={{ padding: "2px 10px", fontSize: 11 }}
              onClick={() => setShowUpdates(true)}
            >
              {t.updatesBannerAction}
            </button>
            <button
              type="button"
              style={{ padding: "2px 8px", fontSize: 11 }}
              onClick={() => setUpdateBannerDismissed(true)}
            >
              {t.dismiss}
            </button>
          </div>
        </div>
      )}

      {banner && (
        <div className={`toast-banner ${banner.kind}`}>
          <span>{banner.text}</span>
          <div style={{ display: "flex", gap: 6 }}>
            {restartRequired && (
              <button
                type="button"
                className="primary"
                style={{ padding: "2px 10px", fontSize: 11 }}
                onClick={handleRestartApp}
              >
                {t.restartNow}
              </button>
            )}
            <button
              type="button"
              style={{ padding: "2px 8px", fontSize: 11 }}
              onClick={() => setBanner(null)}
            >
              {t.dismiss}
            </button>
          </div>
        </div>
      )}

      <main className="main-grid">
        {/* Column 1: Preview */}
        <section className="pane">
          <div className="pane-header">
            <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
              <Film size={15} /> {t.preview}
              {media && media.hasVideo && (
                <span className="badge" dir="ltr">
                  {media.displayWidth}×{media.displayHeight}
                  {media.rotation ? ` (rot ${media.rotation}°)` : ""}
                </span>
              )}
            </span>
            {detectedLang && (
              <span className="badge ok">
                {t.langLabel}: {detectedLang}
              </span>
            )}
          </div>
          <div className="pane-body" style={{ display: "flex", flexDirection: "column" }}>
            {media ? (
              <PreviewPlayer
                media={media}
                cues={cues}
                style={style}
                safeArea={safeArea}
                currentTimeMs={currentTimeMs}
                previewFrameUrl={previewFrameUrl}
                t={t}
                onTimeChange={setCurrentTimeMs}
                onActiveCueChange={setActiveCueIndex}
                onRequestFrame={requestPreviewFrame}
                waveformSlot={
                  <WaveformTimeline
                    waveform={waveform}
                    loading={waveformLoading}
                    durationMs={media.durationMs}
                    currentTimeMs={currentTimeMs}
                    cues={cues}
                    activeCueId={activeCueId}
                    onSeek={setCurrentTimeMs}
                    onUpdateCuesLive={(next) => handleCuesChange(next, false)}
                    onCommitCueTiming={handleCommitCueTiming}
                    t={t}
                  />
                }
              />
            ) : (
              <div style={{ margin: "auto", width: "100%", maxWidth: 420 }}>
                <DropZone
                  onPickFile={pickMediaFile}
                  onImportSubtitle={pickAndImportSubtitle}
                  isDraggingFile={isDraggingFile}
                  disabled={busy}
                  t={t}
                />
              </div>
            )}
          </div>
        </section>

        {/* Column 2: Subtitle Editor */}
        <section className="pane">
          <div className="pane-header">
            <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
              <Subtitles size={15} /> {t.subtitles} ({cues.length})
            </span>
            <div style={{ display: "flex", gap: 6 }}>
              {rawWords.length > 0 && (
                <button type="button" onClick={handleResegment} disabled={busy}>
                  {t.autoWrap}
                </button>
              )}
              <button
                type="button"
                onClick={() => exportSubtitle("srt")}
                disabled={cues.length === 0 || busy}
              >
                <FileText size={13} /> .SRT
              </button>
              <button
                type="button"
                onClick={() => exportSubtitle("vtt")}
                disabled={cues.length === 0 || busy}
              >
                .VTT
              </button>
              <button
                type="button"
                onClick={() => exportSubtitle("ass")}
                disabled={cues.length === 0 || busy}
              >
                .ASS
              </button>
            </div>
          </div>

          <div className="context-biasing-box">
            <div className="context-biasing-row">
              <span className="style-label" style={{ whiteSpace: "nowrap", fontWeight: 600 }}>
                {t.contextBiasingLabel}
              </span>
              <input
                type="text"
                className="context-biasing-input"
                value={contextBiasingText}
                onChange={(e) => setContextBiasingText(e.target.value)}
                onBlur={() => persistSettings({ contextPhrases: parseContextPhrases(contextBiasingText) })}
                placeholder={t.contextBiasingPlaceholder}
                disabled={busy}
              />
            </div>
            <div className="context-biasing-hint">{t.contextBiasingHint}</div>
          </div>

          <div className="pane-body">
            <SubtitleEditor
              cues={cues}
              activeCueIndex={activeCueIndex}
              globalDir={style.direction}
              dualLangEnabled={Boolean(style.dualLang?.enabled)}
              secondaryDir={style.dualLang?.secondaryStyle.direction ?? "auto"}
              canUndo={canUndo}
              canRedo={canRedo}
              t={t}
              onChange={handleCuesChange}
              onSeek={setCurrentTimeMs}
              onUndo={handleUndo}
              onRedo={handleRedo}
              onCommitUndoSnapshot={handleCommitUndoSnapshot}
              onImportSubtitle={pickAndImportSubtitle}
              onImportSecondarySubtitle={pickAndImportSecondarySubtitle}
            />
          </div>
        </section>

        {/* Column 3: Style & Render */}
        <section className="pane">
          <div className="pane-header">
            <span>{t.styleAndExport}</span>
          </div>
          <div className="pane-body">
            <StyleControls
              style={style}
              isVertical={isVertical}
              safeArea={safeArea}
              forcePngOverlay={forcePngOverlay}
              rtlMarksInSrt={rtlMarksInSrt}
              t={t}
              onChange={(next) => {
                setStyle(next);
                persistSettings({ defaultStyle: next });
              }}
              onSafeAreaChange={setSafeArea}
              onForcePngChange={(val) => {
                setForcePngOverlay(val);
                persistSettings({ forcePngOverlay: val });
              }}
              onRtlMarksChange={(val) => {
                setRtlMarksInSrt(val);
                persistSettings({ rtlMarksInSrt: val });
              }}
              fonts={fonts}
              customPresets={settings?.customStylePresets ?? []}
              onImportFont={handleImportFont}
              onDeleteFont={handleDeleteFont}
              onOpenFontsFolder={() => openFolder("fonts")}
              onSaveCustomPreset={handleSaveCustomPreset}
              onDeleteCustomPreset={handleDeleteCustomPreset}
            />

            <div className="style-section" style={{ borderBottom: "none" }}>
              <div className="style-label" style={{ fontWeight: 700, color: "var(--text)" }}>
                {t.renderVideo}
              </div>
              <div className="style-row">
                <span className="style-label">{t.mode}</span>
                <select
                  value={renderMode}
                  onChange={(e) => setRenderMode(e.target.value as RenderMode)}
                  style={{ width: 175 }}
                >
                  <option value="hardsub_auto">{t.hardsubAuto}</option>
                  <option value="hardsub_png_overlay">{t.hardsubPngRtl}</option>
                  <option value="softsub">{t.softsubCopy}</option>
                </select>
              </div>
              {renderMode !== "softsub" && (
                <>
                  <div className="style-row">
                    <span className="style-label">{t.outputQuality}</span>
                    <select
                      value={quality.preset}
                      onChange={(e) => {
                        const next: QualitySettings = {
                          ...quality,
                          preset: e.target.value as QualityPreset,
                        };
                        setQuality(next);
                        persistSettings({ defaultQuality: next });
                      }}
                      style={{ width: 175 }}
                    >
                      <option value="best">{t.qualityBest}</option>
                      <option value="good">{t.qualityGood}</option>
                      <option value="medium">{t.qualityMedium}</option>
                      <option value="custom">{t.qualityCustom}</option>
                      <option value="target_size">{t.qualityTargetSize}</option>
                    </select>
                  </div>

                  {quality.preset === "custom" && (
                    <div
                      style={{
                        border: "1px solid var(--border)",
                        borderRadius: 8,
                        padding: 8,
                        background: "var(--surface)",
                        display: "flex",
                        flexDirection: "column",
                        gap: 8,
                      }}
                    >
                      <div className="style-row">
                        <span className="style-label">{t.customModeLabel}</span>
                        <select
                          value={quality.customMode}
                          onChange={(e) => {
                            const next: QualitySettings = {
                              ...quality,
                              customMode: e.target.value as CustomQualityMode,
                            };
                            setQuality(next);
                            persistSettings({ defaultQuality: next });
                          }}
                          style={{ width: 130 }}
                        >
                          <option value="percent">{t.customModePercent}</option>
                          <option value="crf">{t.customModeCrf}</option>
                          <option value="bitrate">{t.customModeBitrate}</option>
                        </select>
                      </div>

                      {quality.customMode === "percent" && (
                        <div className="slider-row">
                          <div className="style-row">
                            <span className="style-label">{t.qualityPercentLabel}</span>
                            <span dir="ltr">
                              {quality.customPercent}% (~CRF{" "}
                              {Math.round(38 - (quality.customPercent / 100) * 24)})
                            </span>
                          </div>
                          <input
                            type="range"
                            min={10}
                            max={100}
                            value={quality.customPercent}
                            onChange={(e) => {
                              const next: QualitySettings = {
                                ...quality,
                                customPercent: Number(e.target.value),
                              };
                              setQuality(next);
                              persistSettings({ defaultQuality: next });
                            }}
                          />
                        </div>
                      )}

                      {quality.customMode === "crf" && (
                        <div className="slider-row">
                          <div className="style-row">
                            <span className="style-label">{t.crfHintLowerBetter}</span>
                            <span dir="ltr">CRF {quality.customCrf ?? 19}</span>
                          </div>
                          <input
                            type="range"
                            min={10}
                            max={38}
                            value={quality.customCrf ?? 19}
                            onChange={(e) => {
                              const next: QualitySettings = {
                                ...quality,
                                customCrf: Number(e.target.value),
                              };
                              setQuality(next);
                              persistSettings({ defaultQuality: next });
                            }}
                          />
                        </div>
                      )}

                      {quality.customMode === "bitrate" && (
                        <div className="style-row">
                          <span className="style-label">{t.bitrateLabel}</span>
                          <input
                            type="number"
                            min={300}
                            max={100000}
                            step={500}
                            dir="ltr"
                            style={{ width: 100 }}
                            value={quality.customBitrateKbps ?? 6000}
                            onChange={(e) => {
                              const next: QualitySettings = {
                                ...quality,
                                customBitrateKbps: Math.max(300, Number(e.target.value) || 6000),
                              };
                              setQuality(next);
                              persistSettings({ defaultQuality: next });
                            }}
                          />
                        </div>
                      )}
                    </div>
                  )}

                  {quality.preset === "target_size" && (
                    <div
                      style={{
                        border: "1px solid var(--border)",
                        borderRadius: 8,
                        padding: 8,
                        background: "var(--surface)",
                        display: "flex",
                        flexDirection: "column",
                        gap: 8,
                      }}
                    >
                      <div className="target-size-presets">
                        {[
                          { mb: 16, label: t.presetWhatsapp16 },
                          { mb: 50, label: t.presetTelegram50 },
                          { mb: 100, label: t.presetInstagram100 },
                        ].map((p) => (
                          <button
                            key={p.mb}
                            type="button"
                            className={Math.round(targetSizeMb) === p.mb ? "active" : ""}
                            style={{ padding: "3px 8px", fontSize: 11 }}
                            onClick={() => {
                              const next: QualitySettings = { ...quality, targetSizeMb: p.mb };
                              setQuality(next);
                              persistSettings({ defaultQuality: next });
                            }}
                          >
                            {p.label}
                          </button>
                        ))}
                      </div>
                      <div className="target-size-row">
                        <span className="style-label">{t.targetSizeLabel}</span>
                        <input
                          type="number"
                          min={1}
                          max={10000}
                          step={1}
                          dir="ltr"
                          style={{ width: 92 }}
                          value={targetSizeMb}
                          onChange={(e) => {
                            const val = Math.max(1, Number(e.target.value) || 16);
                            const next: QualitySettings = { ...quality, targetSizeMb: val };
                            setQuality(next);
                            persistSettings({ defaultQuality: next });
                          }}
                        />
                      </div>
                    </div>
                  )}
                </>
              )}

              {media?.hasVideo && sizeEstimate && (
                <>
                  <div
                    className={`size-estimate-badge ${sizeEstimate.belowAudioFloor ? "warn" : ""}`}
                  >
                    <span>
                      {t.estSizeLabel}: ~{sizeEstimate.estimatedMb.toFixed(1)} MB
                    </span>
                  </div>
                  {sizeEstimate.belowAudioFloor && (
                    <div className="glyph-warning-pill" role="alert">
                      <AlertTriangle size={14} style={{ flexShrink: 0, marginTop: 1 }} />
                      <span>{t.belowAudioFloorWarning}</span>
                    </div>
                  )}
                </>
              )}

              {ffmpegStatus && ffmpegStatus.hwEncoders.length > 0 && (
                <div className="style-row">
                  <span
                    className="style-label"
                    style={{ display: "flex", alignItems: "center", gap: 4 }}
                  >
                    <Cpu size={12} /> {t.encoder}
                  </span>
                  <select
                    value={hwEncoder}
                    onChange={(e) => setHwEncoder(e.target.value)}
                    style={{ width: 175 }}
                  >
                    <option value="">{t.softwareX264}</option>
                    {ffmpegStatus.hwEncoders.map((enc) => (
                      <option key={enc} value={enc}>
                        {enc}
                      </option>
                    ))}
                  </select>
                </div>
              )}

              <button
                type="button"
                className="primary"
                style={{ width: "100%", justifyContent: "center", padding: "9px 12px" }}
                disabled={!media?.hasVideo || cues.length === 0 || busy}
                onClick={runRender}
              >
                <Download size={14} /> {t.renderBtn}
              </button>
            </div>
          </div>
        </section>
      </main>

      {progress && <ProgressBar progress={progress} t={t} onCancel={handleCancel} />}

      {showLogs && (
        <LogPanel
          logs={logs}
          logFilePath={logFilePath}
          t={t}
          onClear={handleClearLogs}
          onClose={() => setShowLogs(false)}
        />
      )}

      {showUpdates && (
        <UpdateModal
          updates={updates}
          checking={checkingUpdates}
          busy={busy}
          t={t}
          onClose={() => setShowUpdates(false)}
          onRecheck={() => runUpdateCheck(true)}
          onDownloadFfmpeg={handleDownloadFfmpeg}
          onDownloadTinyasr={handleDownloadTinyasr}
          onDownloadModel={handleDownloadModel}
        />
      )}

      {showModels && (
        <ModelManager
          models={models}
          modelsDir={modelsDir}
          appPaths={appPaths}
          ffmpegStatus={ffmpegStatus}
          customFfmpegPath={settings?.customFfmpegPath ?? ""}
          busy={busy}
          t={t}
          onClose={() => setShowModels(false)}
          onDownload={handleDownloadModel}
          onDelete={handleDeleteModel}
          onSaveFfmpegPath={async (path) => {
            await persistSettings({ customFfmpegPath: path.trim() || null });
            await refreshSystem();
          }}
          onDownloadFfmpeg={handleDownloadFfmpeg}
          onRefresh={refreshSystem}
          onOpenFolder={openFolder}
        />
      )}

      {pendingPreTranscribe && (
        <PreTranscribeModal
          missingModels={pendingPreTranscribe.missingModels}
          isDownloading={downloadingMissing}
          t={t}
          onConfirm={handleConfirmPreTranscribeDownload}
          onCancel={() => {
            if (!downloadingMissing) setPendingPreTranscribe(null);
          }}
        />
      )}

      {showProjects && (
        <ProjectsModal
          projects={projects}
          busy={busy}
          t={t}
          onLoadProject={handleLoadProject}
          onDeleteProject={handleDeleteProject}
          onOpenProjectsFolder={() => openFolder("projects")}
          onClose={() => setShowProjects(false)}
        />
      )}

      {showBatchQueue && (
        <BatchQueueModal
          items={batchItems}
          outputDir={batchOutputDir}
          actionMode={batchActionMode}
          isRunning={batchRunning}
          t={t}
          onAddVideos={async () => {
            const selected = await open({
              multiple: true,
              filters: [
                {
                  name: "Media Files",
                  extensions: [
                    "mp4",
                    "mkv",
                    "mov",
                    "webm",
                    "avi",
                    "mp3",
                    "wav",
                    "m4a",
                    "flac",
                    "ogg",
                    "aac",
                    "m4v",
                  ],
                },
              ],
            });
            if (Array.isArray(selected) && selected.length > 0) {
              await enqueueBatchFiles(selected);
            }
          }}
          onPickOutputDir={async () => {
            const dir = await open({ directory: true, multiple: false });
            if (typeof dir === "string" && dir.trim()) {
              setBatchOutputDir(dir);
            }
          }}
          onClearOutputDir={() => setBatchOutputDir(null)}
          onActionModeChange={setBatchActionMode}
          onRemoveItem={async (id) => {
            const updated = await invoke<BatchQueueItem[]>("batch_remove_item", { id });
            setBatchItems(updated);
          }}
          onStart={handleStartBatch}
          onCancel={async () => {
            batchCancelledRef.current = true;
            const updated = await invoke<BatchQueueItem[]>("batch_cancel_pending");
            setBatchItems(updated);
            await invoke("cancel_active_job").catch(() => {});
          }}
          onClearCompleted={async () => {
            const updated = await invoke<BatchQueueItem[]>("batch_clear_completed");
            setBatchItems(updated);
          }}
          onClose={() => setShowBatchQueue(false)}
        />
      )}

      {isDraggingFile && (
        <div className="global-drop-overlay">
          <div className="global-drop-card">
            <Upload size={38} style={{ color: "var(--accent)" }} />
            <div style={{ fontSize: 18, fontWeight: 700 }}>{t.dropOverlayTitle}</div>
            <div style={{ color: "var(--muted)", fontSize: 13, lineHeight: 1.6 }}>
              {t.dropOverlayDesc}
            </div>
            <div style={{ color: "var(--accent)", fontSize: 12, fontWeight: 600 }}>
              {t.dropOverlayBatchHint}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
