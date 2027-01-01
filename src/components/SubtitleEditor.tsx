import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  ChevronRight,
  Clock,
  FileUp,
  Languages,
  Merge,
  Plus,
  Redo2,
  Replace,
  Scissors,
  Search,
  Trash2,
  Undo2,
  X,
} from "lucide-react";
import type { CueDir, SubtitleCue, TextDir } from "../types/subtitle";
import { detectDirectionClient, formatTimecode, parseTimecode } from "../types/subtitle";
import type { Translations } from "../i18n/translations";

interface SubtitleEditorProps {
  cues: SubtitleCue[];
  activeCueIndex: number | null;
  globalDir: TextDir;
  dualLangEnabled?: boolean;
  secondaryDir?: TextDir;
  canUndo?: boolean;
  canRedo?: boolean;
  t: Translations;
  onChange: (next: SubtitleCue[], commitUndo?: boolean) => void;
  onSeek: (ms: number) => void;
  onUndo?: () => void;
  onRedo?: () => void;
  onCommitUndoSnapshot?: () => void;
  onImportSubtitle?: () => void;
  onImportSecondarySubtitle?: () => void;
}

interface FindMatch {
  cueIndex: number;
  field: "text" | "secondaryText";
  start: number;
  end: number;
}

function findOccurrences(haystack: string, needle: string, caseSensitive: boolean): { start: number; end: number }[] {
  if (!needle) return [];
  const source = caseSensitive ? haystack : haystack.toLocaleLowerCase();
  const query = caseSensitive ? needle : needle.toLocaleLowerCase();
  if (!query) return [];

  const results: { start: number; end: number }[] = [];
  let pos = 0;
  while (pos <= source.length - query.length) {
    const found = source.indexOf(query, pos);
    if (found < 0) break;
    results.push({ start: found, end: found + query.length });
    pos = found + Math.max(1, query.length);
  }
  return results;
}

function replaceAllOccurrences(
  haystack: string,
  needle: string,
  replacement: string,
  caseSensitive: boolean,
): { text: string; count: number } {
  const occurrences = findOccurrences(haystack, needle, caseSensitive);
  if (occurrences.length === 0) return { text: haystack, count: 0 };
  let out = "";
  let cursor = 0;
  for (const occ of occurrences) {
    out += haystack.slice(cursor, occ.start) + replacement;
    cursor = occ.end;
  }
  out += haystack.slice(cursor);
  return { text: out, count: occurrences.length };
}

export const SubtitleEditor: React.FC<SubtitleEditorProps> = ({
  cues,
  activeCueIndex,
  globalDir,
  dualLangEnabled = false,
  secondaryDir = "auto",
  canUndo = false,
  canRedo = false,
  t,
  onChange,
  onSeek,
  onUndo,
  onRedo,
  onCommitUndoSnapshot,
  onImportSubtitle,
  onImportSecondarySubtitle,
}) => {
  const [shiftMs, setShiftMs] = useState("250");
  const [showFindReplace, setShowFindReplace] = useState(false);
  const [findQuery, setFindQuery] = useState("");
  const [replaceQuery, setReplaceQuery] = useState("");
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [activeMatchIdx, setActiveMatchIdx] = useState(0);

  const typingDebounceRef = useRef<number | null>(null);
  const typingDirtyRef = useRef(false);

  const clearTypingTimer = () => {
    if (typingDebounceRef.current !== null) {
      window.clearTimeout(typingDebounceRef.current);
      typingDebounceRef.current = null;
    }
  };

  const flushTypingSnapshot = () => {
    clearTypingTimer();
    if (typingDirtyRef.current) {
      typingDirtyRef.current = false;
      onCommitUndoSnapshot?.();
    }
  };

  useEffect(() => {
    return () => {
      clearTypingTimer();
    };
  }, []);

  const scheduleTypingSnapshot = () => {
    typingDirtyRef.current = true;
    clearTypingTimer();
    typingDebounceRef.current = window.setTimeout(() => {
      typingDebounceRef.current = null;
      if (typingDirtyRef.current) {
        typingDirtyRef.current = false;
        onCommitUndoSnapshot?.();
      }
    }, 450);
  };

  const reindex = (list: SubtitleCue[]): SubtitleCue[] =>
    list.map((c, idx) => ({ ...c, index: idx + 1 }));

  const commitDiscreteChange = (next: SubtitleCue[]) => {
    flushTypingSnapshot();
    onChange(next, true);
  };

  const updateText = (idx: number, text: string) => {
    const next = [...cues];
    const dir: CueDir = detectDirectionClient(text, globalDir);
    next[idx] = { ...next[idx], text, dir };
    onChange(next, false);
    scheduleTypingSnapshot();
  };

  const updateSecondaryText = (idx: number, secondaryText: string) => {
    const next = [...cues];
    const current = next[idx];
    next[idx] = {
      ...current,
      secondaryText,
      secondaryDir: current.secondaryDir ?? null,
    };
    onChange(next, false);
    scheduleTypingSnapshot();
  };

  const updateSecondaryDir = (idx: number, value: string) => {
    const next = [...cues];
    const nextDir: CueDir | null =
      value === "rtl" ? "rtl" : value === "ltr" ? "ltr" : null;
    next[idx] = { ...next[idx], secondaryDir: nextDir };
    commitDiscreteChange(next);
  };

  const updateTime = (idx: number, field: "startMs" | "endMs", raw: string) => {
    const parsed = parseTimecode(raw);
    if (parsed === null) return;
    const clamped = Math.max(0, parsed);
    if (clamped === cues[idx][field]) return;
    const next = [...cues];
    next[idx] = { ...next[idx], [field]: clamped };
    commitDiscreteChange(next);
  };

  const toggleDir = (idx: number) => {
    const next = [...cues];
    next[idx] = { ...next[idx], dir: next[idx].dir === "rtl" ? "ltr" : "rtl" };
    commitDiscreteChange(next);
  };

  const splitCue = (idx: number) => {
    const cue = cues[idx];
    const tokens = cue.text.replace(/\n/g, " ").split(/\s+/).filter(Boolean);
    if (tokens.length < 2) return;
    const midTok = Math.ceil(tokens.length / 2);
    const midTime = Math.round((cue.startMs + cue.endMs) / 2);
    const textA = tokens.slice(0, midTok).join(" ");
    const textB = tokens.slice(midTok).join(" ");

    let secA: string | null | undefined = cue.secondaryText ?? null;
    let secB: string | null | undefined = cue.secondaryText != null ? "" : null;
    if (cue.secondaryText && cue.secondaryText.trim().length > 0) {
      const secTokens = cue.secondaryText.replace(/\n/g, " ").split(/\s+/).filter(Boolean);
      if (secTokens.length >= 2) {
        const secMid = Math.ceil(secTokens.length / 2);
        secA = secTokens.slice(0, secMid).join(" ");
        secB = secTokens.slice(secMid).join(" ");
      } else {
        secA = cue.secondaryText;
        secB = "";
      }
    }

    const cueA: SubtitleCue = {
      ...cue,
      endMs: midTime,
      text: textA,
      words: [],
      dir: detectDirectionClient(textA, globalDir),
      secondaryText: secA,
      secondaryDir: cue.secondaryDir ?? null,
    };
    const cueB: SubtitleCue = {
      ...cue,
      startMs: midTime,
      text: textB,
      words: [],
      dir: detectDirectionClient(textB, globalDir),
      secondaryText: secB,
      secondaryDir: cue.secondaryDir ?? null,
    };
    const next = [...cues];
    next.splice(idx, 1, cueA, cueB);
    commitDiscreteChange(reindex(next));
  };

  const mergeWithNext = (idx: number) => {
    if (idx + 1 >= cues.length) return;
    const a = cues[idx];
    const b = cues[idx + 1];
    const mergedText = `${a.text.replace(/\n/g, " ")} ${b.text.replace(/\n/g, " ")}`.trim();

    const hasSecondary = a.secondaryText != null || b.secondaryText != null;
    const mergedSecondary = [a.secondaryText, b.secondaryText]
      .filter((s): s is string => typeof s === "string" && s.trim().length > 0)
      .map((s) => s.replace(/\n/g, " ").trim())
      .join(" ");

    const merged: SubtitleCue = {
      index: a.index,
      startMs: a.startMs,
      endMs: Math.max(a.endMs, b.endMs),
      text: mergedText,
      words: [...a.words, ...b.words],
      dir: detectDirectionClient(mergedText, globalDir),
      secondaryText: hasSecondary ? mergedSecondary : null,
      secondaryDir: a.secondaryDir ?? b.secondaryDir ?? null,
    };
    const next = [...cues];
    next.splice(idx, 2, merged);
    commitDiscreteChange(reindex(next));
  };

  const deleteCue = (idx: number) => {
    const next = cues.filter((_, i) => i !== idx);
    commitDiscreteChange(reindex(next));
  };

  const addCue = () => {
    const lastEnd = cues.length > 0 ? cues[cues.length - 1].endMs + 200 : 0;
    const defaultSecDir: CueDir | null =
      secondaryDir === "rtl" || secondaryDir === "ltr" ? secondaryDir : null;
    const newCue: SubtitleCue = {
      index: cues.length + 1,
      startMs: lastEnd,
      endMs: lastEnd + 2000,
      text: "",
      words: [],
      dir: globalDir === "ltr" ? "ltr" : "rtl",
      secondaryText: dualLangEnabled ? "" : null,
      secondaryDir: dualLangEnabled ? defaultSecDir : null,
    };
    commitDiscreteChange([...cues, newCue]);
  };

  const shiftAll = (delta: number) => {
    if (!Number.isFinite(delta) || delta === 0) return;
    const next = cues.map((c) => ({
      ...c,
      startMs: Math.max(0, c.startMs + delta),
      endMs: Math.max(100, c.endMs + delta),
      words: c.words.map((w) => ({
        ...w,
        startMs: Math.max(0, w.startMs + delta),
        endMs: Math.max(0, w.endMs + delta),
      })),
    }));
    commitDiscreteChange(next);
  };

  const matches = useMemo<FindMatch[]>(() => {
    if (!findQuery) return [];
    const found: FindMatch[] = [];
    for (let i = 0; i < cues.length; i++) {
      const cue = cues[i];
      for (const occ of findOccurrences(cue.text, findQuery, caseSensitive)) {
        found.push({ cueIndex: i, field: "text", start: occ.start, end: occ.end });
      }
      if (dualLangEnabled && cue.secondaryText) {
        for (const occ of findOccurrences(cue.secondaryText, findQuery, caseSensitive)) {
          found.push({
            cueIndex: i,
            field: "secondaryText",
            start: occ.start,
            end: occ.end,
          });
        }
      }
    }
    return found;
  }, [cues, findQuery, caseSensitive, dualLangEnabled]);

  useEffect(() => {
    setActiveMatchIdx(0);
  }, [findQuery, caseSensitive, dualLangEnabled]);

  const clampedMatchIdx =
    matches.length > 0 ? Math.min(activeMatchIdx, matches.length - 1) : 0;

  const handleFindNext = () => {
    if (matches.length === 0) return;
    const nextIdx = (clampedMatchIdx + 1) % matches.length;
    setActiveMatchIdx(nextIdx);
    const targetCue = cues[matches[nextIdx].cueIndex];
    if (targetCue) {
      onSeek(targetCue.startMs);
    }
  };

  const handleReplaceOne = () => {
    if (matches.length === 0) return;
    const match = matches[clampedMatchIdx];
    const cue = cues[match.cueIndex];
    if (!cue) return;

    const next = [...cues];
    if (match.field === "text") {
      const updatedText =
        cue.text.slice(0, match.start) + replaceQuery + cue.text.slice(match.end);
      next[match.cueIndex] = {
        ...cue,
        text: updatedText,
        dir: detectDirectionClient(updatedText, globalDir),
      };
    } else {
      const prevSec = cue.secondaryText ?? "";
      const updatedSec =
        prevSec.slice(0, match.start) + replaceQuery + prevSec.slice(match.end);
      next[match.cueIndex] = {
        ...cue,
        secondaryText: updatedSec,
      };
    }

    commitDiscreteChange(next);
    onSeek(cue.startMs);
  };

  const handleReplaceAll = () => {
    if (!findQuery || matches.length === 0) return;
    let changed = false;
    const next = cues.map((cue) => {
      const primaryRes = replaceAllOccurrences(
        cue.text,
        findQuery,
        replaceQuery,
        caseSensitive,
      );
      let secText = cue.secondaryText;
      let secCount = 0;
      if (dualLangEnabled && typeof cue.secondaryText === "string" && cue.secondaryText.length > 0) {
        const secRes = replaceAllOccurrences(
          cue.secondaryText,
          findQuery,
          replaceQuery,
          caseSensitive,
        );
        secText = secRes.text;
        secCount = secRes.count;
      }
      if (primaryRes.count === 0 && secCount === 0) {
        return cue;
      }
      changed = true;
      return {
        ...cue,
        text: primaryRes.text,
        dir:
          primaryRes.count > 0
            ? detectDirectionClient(primaryRes.text, globalDir)
            : cue.dir,
        secondaryText: secText,
      };
    });

    if (changed) {
      commitDiscreteChange(next);
      setActiveMatchIdx(0);
    }
  };

  const activeMatchedCueIndex =
    showFindReplace && matches.length > 0 ? matches[clampedMatchIdx]?.cueIndex ?? null : null;

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      <div
        className="editor-toolbar"
        style={{
          margin: "-12px -14px 0 -14px",
          marginBottom: showFindReplace ? 0 : 10,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
          <button
            type="button"
            onClick={() => {
              flushTypingSnapshot();
              onUndo?.();
            }}
            disabled={!canUndo}
            title={t.undoBtn}
            style={{ padding: "4px 8px", fontSize: 12 }}
          >
            <Undo2 size={13} /> {t.undoBtn}
          </button>
          <button
            type="button"
            onClick={() => {
              flushTypingSnapshot();
              onRedo?.();
            }}
            disabled={!canRedo}
            title={t.redoBtn}
            style={{ padding: "4px 8px", fontSize: 12 }}
          >
            <Redo2 size={13} /> {t.redoBtn}
          </button>
          <button
            type="button"
            className={showFindReplace ? "active" : ""}
            onClick={() => setShowFindReplace((v) => !v)}
            style={{ padding: "4px 8px", fontSize: 12 }}
          >
            <Search size={13} /> {t.findReplaceBtn}
          </button>
        </div>

        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: 6,
            marginInlineStart: "auto",
            flexWrap: "wrap",
          }}
        >
          {onImportSubtitle && (
            <button
              type="button"
              onClick={onImportSubtitle}
              style={{ padding: "4px 8px", fontSize: 12 }}
            >
              <FileUp size={13} /> {t.importSubtitles}
            </button>
          )}
          {dualLangEnabled && onImportSecondarySubtitle && (
            <button
              type="button"
              onClick={onImportSecondarySubtitle}
              disabled={cues.length === 0}
              style={{ padding: "4px 8px", fontSize: 12 }}
            >
              <Languages size={13} /> {t.importSecondaryTrack}
            </button>
          )}
        </div>
      </div>

      {showFindReplace && (
        <div
          className="find-replace-bar"
          style={{ margin: "0 -14px 10px -14px" }}
        >
          <div className="find-replace-row">
            <input
              type="text"
              value={findQuery}
              onChange={(e) => setFindQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  handleFindNext();
                }
              }}
              placeholder={t.findPlaceholder}
            />
            <input
              type="text"
              value={replaceQuery}
              onChange={(e) => setReplaceQuery(e.target.value)}
              placeholder={t.replacePlaceholder}
            />
            <label
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: 4,
                fontSize: 11,
                color: "var(--muted)",
                cursor: "pointer",
              }}
            >
              <input
                type="checkbox"
                checked={caseSensitive}
                onChange={(e) => setCaseSensitive(e.target.checked)}
              />
              {t.caseSensitive}
            </label>
            <button
              type="button"
              onClick={() => setShowFindReplace(false)}
              style={{ padding: "3px 6px" }}
              title={t.close}
            >
              <X size={13} />
            </button>
          </div>
          <div className="find-replace-row">
            <span className="find-match-count">
              {matches.length > 0
                ? t.matchOfTotal(clampedMatchIdx + 1, matches.length)
                : t.noMatches}
            </span>
            <button
              type="button"
              onClick={handleFindNext}
              disabled={matches.length === 0}
              style={{ padding: "4px 9px", fontSize: 12 }}
            >
              <ChevronRight size={13} /> {t.findNext}
            </button>
            <button
              type="button"
              onClick={handleReplaceOne}
              disabled={matches.length === 0}
              style={{ padding: "4px 9px", fontSize: 12 }}
            >
              <Replace size={13} /> {t.replaceOne}
            </button>
            <button
              type="button"
              onClick={handleReplaceAll}
              disabled={matches.length === 0}
              style={{ padding: "4px 9px", fontSize: 12 }}
            >
              {t.replaceAll}
            </button>
          </div>
        </div>
      )}

      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 8,
          marginBottom: 10,
          flexWrap: "wrap",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
          <Clock size={14} style={{ color: "var(--muted)" }} />
          <input
            type="number"
            value={shiftMs}
            onChange={(e) => setShiftMs(e.target.value)}
            style={{ width: 72 }}
            title={t.offsetMsTitle}
          />
          <button
            type="button"
            onClick={() => shiftAll(-Math.abs(Number(shiftMs) || 0))}
            disabled={cues.length === 0}
            title={t.shiftEarlierTitle}
          >
            -{Math.abs(Number(shiftMs) || 0)}ms
          </button>
          <button
            type="button"
            onClick={() => shiftAll(Math.abs(Number(shiftMs) || 0))}
            disabled={cues.length === 0}
            title={t.shiftLaterTitle}
          >
            +{Math.abs(Number(shiftMs) || 0)}ms
          </button>
        </div>
        <button type="button" onClick={addCue}>
          <Plus size={14} /> {t.addCue}
        </button>
      </div>

      {cues.length === 0 ? (
        <div
          style={{
            color: "var(--muted)",
            textAlign: "center",
            padding: "48px 16px",
            border: "1px dashed var(--border)",
            borderRadius: 10,
            lineHeight: 1.7,
          }}
        >
          {t.noCuesHint}
        </div>
      ) : (
        <div className="cue-list">
          {cues.map((cue, idx) => {
            const isActive = activeCueIndex === idx || activeMatchedCueIndex === idx;
            const effectiveSecDir: CueDir =
              cue.secondaryDir ??
              detectDirectionClient(cue.secondaryText ?? "", secondaryDir);

            return (
              <div key={cue.index} className={`cue-row ${isActive ? "active" : ""}`}>
                <div className="cue-meta">
                  <button
                    type="button"
                    onClick={() => onSeek(cue.startMs)}
                    style={{ padding: "2px 7px", fontSize: 11, fontWeight: 700 }}
                    title={t.jumpCueTitle}
                  >
                    #{cue.index}
                  </button>
                  <input
                    type="text"
                    className="cue-time-input"
                    dir="ltr"
                    defaultValue={formatTimecode(cue.startMs)}
                    key={`s-${cue.index}-${cue.startMs}`}
                    onBlur={(e) => updateTime(idx, "startMs", e.target.value)}
                  />
                  <span style={{ color: "var(--muted)" }}>→</span>
                  <input
                    type="text"
                    className="cue-time-input"
                    dir="ltr"
                    defaultValue={formatTimecode(cue.endMs)}
                    key={`e-${cue.index}-${cue.endMs}`}
                    onBlur={(e) => updateTime(idx, "endMs", e.target.value)}
                  />
                  <button
                    type="button"
                    onClick={() => toggleDir(idx)}
                    style={{ padding: "2px 6px", fontSize: 10, marginInlineStart: "auto" }}
                    title={t.toggleDirTitle}
                  >
                    {cue.dir.toUpperCase()}
                  </button>
                  <button
                    type="button"
                    onClick={() => splitCue(idx)}
                    style={{ padding: "3px 6px" }}
                    title={t.splitCueTitle}
                  >
                    <Scissors size={12} />
                  </button>
                  <button
                    type="button"
                    onClick={() => mergeWithNext(idx)}
                    disabled={idx + 1 >= cues.length}
                    style={{ padding: "3px 6px" }}
                    title={t.mergeCueTitle}
                  >
                    <Merge size={12} />
                  </button>
                  <button
                    type="button"
                    className="danger"
                    onClick={() => deleteCue(idx)}
                    style={{ padding: "3px 6px" }}
                    title={t.deleteCueTitle}
                  >
                    <Trash2 size={12} />
                  </button>
                </div>

                <textarea
                  className="cue-textarea"
                  dir={cue.dir}
                  style={{ unicodeBidi: "plaintext" }}
                  value={cue.text}
                  onChange={(e) => updateText(idx, e.target.value)}
                  onFocus={() => onSeek(cue.startMs)}
                  onBlur={flushTypingSnapshot}
                />

                {dualLangEnabled && (
                  <div className="cue-secondary-wrap">
                    <div className="cue-secondary-header">
                      <span>{t.secondaryLineLabel}</span>
                      <select
                        value={cue.secondaryDir ?? "auto"}
                        onChange={(e) => updateSecondaryDir(idx, e.target.value)}
                        style={{ padding: "2px 6px", fontSize: 10 }}
                        title={t.secondaryDirection}
                      >
                        <option value="auto">{t.dirAuto}</option>
                        <option value="rtl">RTL</option>
                        <option value="ltr">LTR</option>
                      </select>
                    </div>
                    <textarea
                      className="cue-secondary-textarea"
                      dir={effectiveSecDir}
                      style={{ unicodeBidi: "plaintext" }}
                      placeholder={t.secondaryLinePlaceholder}
                      value={cue.secondaryText ?? ""}
                      onChange={(e) => updateSecondaryText(idx, e.target.value)}
                      onFocus={() => onSeek(cue.startMs)}
                      onBlur={flushTypingSnapshot}
                    />
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
