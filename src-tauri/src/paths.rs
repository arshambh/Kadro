use crate::models::{AppPathsInfo, MigrationReport};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Manager};

pub const BUNDLED_FONT_FILES: &[&str] = &[
    "Vazirmatn-Regular.ttf",
    "Vazirmatn-SemiBold.ttf",
    "Vazirmatn-Bold.ttf",
];

static PROBE_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct PortablePaths {
    pub app_root: PathBuf,
    pub settings_file: PathBuf,
    pub core_dir: PathBuf,
    pub models_dir: PathBuf,
    pub fonts_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub projects_dir: PathBuf,
}

impl PortablePaths {
    pub fn from_root(app_root: PathBuf) -> Self {
        Self {
            settings_file: app_root.join("settings.json"),
            core_dir: app_root.join("core"),
            models_dir: app_root.join("models"),
            fonts_dir: app_root.join("fonts"),
            logs_dir: app_root.join("logs"),
            projects_dir: app_root.join("projects"),
            app_root,
        }
    }

    pub fn to_info(&self, writable: bool, migration_report: MigrationReport) -> AppPathsInfo {
        AppPathsInfo {
            app_root: self.app_root.to_string_lossy().to_string(),
            settings_file: self.settings_file.to_string_lossy().to_string(),
            core_dir: self.core_dir.to_string_lossy().to_string(),
            models_dir: self.models_dir.to_string_lossy().to_string(),
            fonts_dir: self.fonts_dir.to_string_lossy().to_string(),
            logs_dir: self.logs_dir.to_string_lossy().to_string(),
            projects_dir: self.projects_dir.to_string_lossy().to_string(),
            writable,
            migration_report,
        }
    }
}

pub fn resolve_app_root_for_os(exe_path: &Path, is_macos: bool) -> PathBuf {
    let exe_dir = exe_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    if is_macos
        && exe_dir.file_name().and_then(|n| n.to_str()) == Some("MacOS")
        && let Some(contents_dir) = exe_dir.parent()
        && contents_dir.file_name().and_then(|n| n.to_str()) == Some("Contents")
        && let Some(bundle_dir) = contents_dir.parent()
        && bundle_dir
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("app"))
    {
        return bundle_dir
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
    }

    exe_dir.to_path_buf()
}

pub fn resolve_app_root() -> PathBuf {
    let exe_path = std::env::current_exe().unwrap_or_default();
    resolve_app_root_for_os(&exe_path, cfg!(target_os = "macos"))
}

pub fn check_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }

    let seq = PROBE_SEQ.fetch_add(1, Ordering::Relaxed);
    let probe = dir.join(format!(
        ".tinysub_write_probe_{}_{}",
        std::process::id(),
        seq
    ));

    let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(&probe) else {
        return false;
    };

    let write_ok = file.write_all(&[1u8]).is_ok() && file.flush().is_ok();
    drop(file);
    let _ = fs::remove_file(&probe);
    write_ok
}

pub fn dedup_paths(dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    for dir in dirs {
        if dir.as_os_str().is_empty() {
            continue;
        }
        let key = fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
        if seen.insert(key) {
            out.push(dir);
        }
    }

    out
}

pub fn collect_legacy_dirs(app: &AppHandle) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(config_dir) = app.path().app_config_dir() {
        candidates.push(config_dir);
    }
    if let Ok(data_dir) = app.path().app_data_dir() {
        candidates.push(data_dir);
    }
    dedup_paths(candidates)
}

fn is_same_or_inside(candidate: &Path, root: &Path) -> bool {
    let norm_root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let norm_cand = fs::canonicalize(candidate).unwrap_or_else(|_| candidate.to_path_buf());
    norm_cand == norm_root || norm_cand.starts_with(&norm_root)
}

fn is_migratable_model_file(file_name: &str, path: &Path) -> bool {
    if file_name == "manifest.json" {
        return true;
    }
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("tzf" | "onnx" | "bin" | "tpar")
    )
}

pub fn migrate_from_legacy_dirs(paths: &PortablePaths, legacy_dirs: &[PathBuf]) -> MigrationReport {
    let mut report = MigrationReport::default();
    let unique_dirs = dedup_paths(legacy_dirs.to_vec());

    for legacy in unique_dirs {
        if is_same_or_inside(&legacy, &paths.app_root) || !legacy.is_dir() {
            continue;
        }

        let legacy_settings = legacy.join("settings.json");
        if legacy_settings.is_file() {
            if paths.settings_file.exists() {
                if !report.settings_copied
                    && !report.skipped_existing.iter().any(|s| s == "settings.json")
                {
                    report.skipped_existing.push("settings.json".to_string());
                }
            } else if let Err(e) = fs::create_dir_all(&paths.app_root) {
                report.errors.push(format!("settings.json: {e}"));
            } else {
                match fs::copy(&legacy_settings, &paths.settings_file) {
                    Ok(_) => report.settings_copied = true,
                    Err(e) => report.errors.push(format!("settings.json: {e}")),
                }
            }
        }

        let legacy_models = legacy.join("models");
        if legacy_models.is_dir() {
            match fs::read_dir(&legacy_models) {
                Err(e) => {
                    report
                        .errors
                        .push(format!("models dir {}: {e}", legacy_models.display()));
                }
                Ok(entries) => {
                    for entry_res in entries {
                        let Ok(entry) = entry_res else {
                            continue;
                        };
                        let src = entry.path();
                        if !src.is_file() {
                            continue;
                        }
                        let Some(name_os) = src.file_name() else {
                            continue;
                        };
                        let name = name_os.to_string_lossy().to_string();
                        if !is_migratable_model_file(&name, &src) {
                            continue;
                        }

                        let dst = paths.models_dir.join(&name);
                        if dst.exists() {
                            let skipped_key = format!("models/{name}");
                            if !report.models_copied.iter().any(|m| m == &name)
                                && !report.skipped_existing.iter().any(|s| s == &skipped_key)
                            {
                                report.skipped_existing.push(skipped_key);
                            }
                            continue;
                        }

                        if let Err(e) = fs::create_dir_all(&paths.models_dir) {
                            report.errors.push(format!("models/{name}: {e}"));
                            continue;
                        }

                        match fs::copy(&src, &dst) {
                            Ok(_) => report.models_copied.push(name),
                            Err(e) => report.errors.push(format!("models/{name}: {e}")),
                        }
                    }
                }
            }
        }
    }

    report
}

pub fn seed_bundled_fonts(fonts_dir: &Path, candidate_dirs: &[PathBuf]) -> Vec<String> {
    let mut seeded = Vec::new();
    if fs::create_dir_all(fonts_dir).is_err() {
        return seeded;
    }

    for &file_name in BUNDLED_FONT_FILES {
        let dst = fonts_dir.join(file_name);
        if dst.exists() {
            continue;
        }

        for dir in candidate_dirs {
            let src = dir.join(file_name);
            if src.is_file() {
                if fs::copy(&src, &dst).is_ok() {
                    seeded.push(file_name.to_string());
                }
                break;
            }
        }
    }

    seeded
}

pub fn open_folder_native(path: &Path) -> Result<(), String> {
    if !path.exists() {
        fs::create_dir_all(path)
            .map_err(|e| format!("Failed to create folder {}: {e}", path.display()))?;
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer for {}: {e}", path.display()))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open Finder for {}: {e}", path.display()))?;
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open folder {}: {e}", path.display()))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "tinysub_paths_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn resolve_app_root_windows_and_linux() {
        let win_root = resolve_app_root_for_os(Path::new(r"C:\Apps\TinySub\TinySub.exe"), false);
        assert_eq!(win_root, PathBuf::from(r"C:\Apps\TinySub"));

        let linux_root = resolve_app_root_for_os(Path::new("/opt/tinysub/tiny-sub"), false);
        assert_eq!(linux_root, PathBuf::from("/opt/tinysub"));

        let rel_root = resolve_app_root_for_os(Path::new("TinySub.exe"), false);
        assert_eq!(rel_root, PathBuf::from("."));
    }

    #[test]
    fn resolve_app_root_macos_bundle_and_standalone() {
        let app_root = resolve_app_root_for_os(
            Path::new("/Applications/TinySub.app/Contents/MacOS/TinySub"),
            true,
        );
        assert_eq!(app_root, PathBuf::from("/Applications"));

        let rel_app_root =
            resolve_app_root_for_os(Path::new("TinySub.app/Contents/MacOS/TinySub"), true);
        assert_eq!(rel_app_root, PathBuf::from("."));

        let standalone_root = resolve_app_root_for_os(Path::new("/usr/local/bin/tinysub"), true);
        assert_eq!(standalone_root, PathBuf::from("/usr/local/bin"));
    }

    #[test]
    fn check_dir_writable_detects_writable_and_non_writable() {
        let root = make_temp_dir("writable");
        let sub = root.join("sub");
        assert!(check_dir_writable(&sub));

        // Probe files must be cleaned up.
        let leftover: Vec<_> = fs::read_dir(&sub)
            .expect("read sub")
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with(".tinysub_write_probe_")
            })
            .collect();
        assert!(leftover.is_empty());

        // Passing a regular file path (and child under it) cannot be created as a directory.
        let blocking_file = root.join("not_a_dir");
        fs::write(&blocking_file, b"lock").expect("write blocking file");
        assert!(!check_dir_writable(&blocking_file));
        assert!(!check_dir_writable(&blocking_file.join("nested")));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn migrate_from_legacy_dirs_skips_duplicates_self_and_never_overwrites() {
        let base = make_temp_dir("migrate");
        let app_root = base.join("app");
        let legacy1 = base.join("legacy1");
        let legacy2 = base.join("legacy2");

        fs::create_dir_all(app_root.join("models")).expect("create app models");
        fs::create_dir_all(legacy1.join("models")).expect("create legacy1 models");
        fs::create_dir_all(legacy2.join("models")).expect("create legacy2 models");

        // Pre-existing files in app_root must NEVER be overwritten.
        fs::write(app_root.join("settings.json"), br#"{"existing":true}"#)
            .expect("write app settings");
        fs::write(app_root.join("models").join("existing.tzf"), b"new_model")
            .expect("write app model");

        // Legacy 1 has settings, existing model, new models, and an unrelated file.
        fs::write(legacy1.join("settings.json"), br#"{"old":true}"#)
            .expect("write legacy1 settings");
        fs::write(legacy1.join("models").join("existing.tzf"), b"old_model")
            .expect("write legacy1 existing");
        fs::write(legacy1.join("models").join("fa.tzf"), b"fa_bytes").expect("write fa");
        fs::write(legacy1.join("models").join("silero_vad.onnx"), b"vad_bytes").expect("write vad");
        fs::write(legacy1.join("models").join("manifest.json"), b"{}").expect("write manifest");
        fs::write(legacy1.join("models").join("notes.txt"), b"ignore").expect("write ignored");

        // Legacy 2 duplicates fa.tzf (must not overwrite legacy1's copy) and adds tinypar.tpar.
        fs::write(legacy2.join("models").join("fa.tzf"), b"fa_override").expect("write fa2");
        fs::write(legacy2.join("models").join("tinypar.tpar"), b"tpar_bytes").expect("write tpar");

        let paths = PortablePaths::from_root(app_root.clone());
        let report = migrate_from_legacy_dirs(
            &paths,
            &[
                app_root.clone(),
                app_root.join("models"),
                legacy1.clone(),
                legacy1.clone(), // duplicate
                legacy2.clone(),
            ],
        );

        assert!(!report.settings_copied);
        assert!(report.errors.is_empty());
        assert!(report.models_copied.contains(&"fa.tzf".to_string()));
        assert!(
            report
                .models_copied
                .contains(&"silero_vad.onnx".to_string())
        );
        assert!(report.models_copied.contains(&"manifest.json".to_string()));
        assert!(report.models_copied.contains(&"tinypar.tpar".to_string()));
        assert!(!report.models_copied.contains(&"existing.tzf".to_string()));
        assert!(!report.models_copied.contains(&"notes.txt".to_string()));

        assert!(
            report
                .skipped_existing
                .contains(&"settings.json".to_string())
        );
        assert!(
            report
                .skipped_existing
                .contains(&"models/existing.tzf".to_string())
        );

        assert_eq!(
            fs::read_to_string(app_root.join("settings.json")).unwrap(),
            r#"{"existing":true}"#
        );
        assert_eq!(
            fs::read(app_root.join("models").join("existing.tzf")).unwrap(),
            b"new_model"
        );
        assert_eq!(
            fs::read(app_root.join("models").join("fa.tzf")).unwrap(),
            b"fa_bytes"
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn migrate_from_legacy_dirs_copies_settings_when_absent() {
        let base = make_temp_dir("migrate_settings");
        let app_root = base.join("app");
        let legacy = base.join("legacy");
        fs::create_dir_all(&app_root).expect("create app_root");
        fs::create_dir_all(&legacy).expect("create legacy");

        fs::write(legacy.join("settings.json"), br#"{"uiLanguage":"en"}"#)
            .expect("write legacy settings");

        let paths = PortablePaths::from_root(app_root.clone());
        let report = migrate_from_legacy_dirs(&paths, &[legacy]);

        assert!(report.settings_copied);
        assert!(report.errors.is_empty());
        assert_eq!(
            fs::read_to_string(paths.settings_file).unwrap(),
            r#"{"uiLanguage":"en"}"#
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn seed_bundled_fonts_copies_missing_without_overwriting() {
        let base = make_temp_dir("seed_fonts");
        let fonts_dir = base.join("fonts");
        let candidate_a = base.join("cand_a");
        let candidate_b = base.join("cand_b");

        fs::create_dir_all(&fonts_dir).expect("create fonts_dir");
        fs::create_dir_all(&candidate_a).expect("create cand_a");
        fs::create_dir_all(&candidate_b).expect("create cand_b");

        fs::write(fonts_dir.join("Vazirmatn-Regular.ttf"), b"existing-regular")
            .expect("write existing font");
        fs::write(candidate_a.join("Vazirmatn-Regular.ttf"), b"new-regular")
            .expect("write cand_a regular");
        fs::write(
            candidate_a.join("Vazirmatn-SemiBold.ttf"),
            b"semibold-bytes",
        )
        .expect("write cand_a semibold");
        fs::write(candidate_b.join("Vazirmatn-Bold.ttf"), b"bold-bytes")
            .expect("write cand_b bold");

        let seeded = seed_bundled_fonts(&fonts_dir, &[candidate_a, candidate_b]);
        assert_eq!(
            seeded,
            vec![
                "Vazirmatn-SemiBold.ttf".to_string(),
                "Vazirmatn-Bold.ttf".to_string(),
            ]
        );
        assert_eq!(
            fs::read(fonts_dir.join("Vazirmatn-Regular.ttf")).unwrap(),
            b"existing-regular"
        );
        assert_eq!(
            fs::read(fonts_dir.join("Vazirmatn-SemiBold.ttf")).unwrap(),
            b"semibold-bytes"
        );
        assert_eq!(
            fs::read(fonts_dir.join("Vazirmatn-Bold.ttf")).unwrap(),
            b"bold-bytes"
        );

        let _ = fs::remove_dir_all(&base);
    }
}
