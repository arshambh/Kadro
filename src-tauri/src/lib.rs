pub mod asr;
pub mod batch;
pub mod commands;
pub mod downloader;
pub mod fonts;
pub mod logger;
pub mod media;
pub mod models;
pub mod paths;
pub mod projects;
pub mod renderer;
pub mod subtitle;
pub mod updater;

use commands::{AppState, load_settings_from_path, save_settings_to_path};
use logger::AppLogger;
use models::MigrationReport;
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

fn collect_candidate_font_dirs(app: &tauri::App) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        candidates.push(res_dir.join("assets").join("fonts"));
        candidates.push(res_dir.join("fonts"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets").join("fonts"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("assets").join("fonts"));
        }
        candidates.push(cwd.join("public").join("fonts"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("public").join("fonts"));
        }
    }
    paths::dedup_paths(candidates)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_root = paths::resolve_app_root();
            let portable_paths = paths::PortablePaths::from_root(app_root);
            let writable = paths::check_dir_writable(&portable_paths.app_root);

            let mut seeded_fonts = Vec::new();
            if writable {
                for dir in [
                    &portable_paths.core_dir,
                    &portable_paths.models_dir,
                    &portable_paths.fonts_dir,
                    &portable_paths.logs_dir,
                    &portable_paths.projects_dir,
                ] {
                    let _ = fs::create_dir_all(dir);
                }

                let candidate_font_dirs = collect_candidate_font_dirs(app);
                seeded_fonts =
                    paths::seed_bundled_fonts(&portable_paths.fonts_dir, &candidate_font_dirs);
            }

            let mut settings = load_settings_from_path(&portable_paths.settings_file);
            let mut migration_report = MigrationReport::default();

            if !settings.legacy_migrated && writable {
                let legacy_dirs = paths::collect_legacy_dirs(app.handle());
                migration_report = paths::migrate_from_legacy_dirs(&portable_paths, &legacy_dirs);

                if migration_report.settings_copied {
                    settings = load_settings_from_path(&portable_paths.settings_file);
                }
                settings.legacy_migrated = true;
                settings.models_dir = None;
                let _ = save_settings_to_path(&portable_paths.settings_file, &settings);
            }

            let logger = AppLogger::default();
            let log_path = portable_paths.logs_dir.join("tinysub.log");
            let log_init_res = logger.init(app.handle().clone(), log_path.clone());

            if !writable {
                let root_disp = portable_paths.app_root.display();
                logger.warn(
                    "paths",
                    format!(
                        "Application folder is read-only ({root_disp}); please move TinySub to a writable folder. | پوشه برنامه فقط‌خواندنی است ({root_disp})؛ لطفاً TinySub را به یک پوشه قابل نوشتن منتقل کنید."
                    ),
                    log_init_res.err(),
                );
            } else if let Err(e) = log_init_res {
                logger.warn(
                    "logger",
                    "Failed to initialize portable log file",
                    Some(e),
                );
            }

            if migration_report.settings_copied
                || !migration_report.models_copied.is_empty()
                || !migration_report.skipped_existing.is_empty()
                || !migration_report.errors.is_empty()
            {
                logger.info(
                    "migration",
                    format!(
                        "Legacy migration: settings_copied={}, models_copied={}, skipped={}, errors={}",
                        migration_report.settings_copied,
                        migration_report.models_copied.len(),
                        migration_report.skipped_existing.len(),
                        migration_report.errors.len()
                    ),
                    if migration_report.errors.is_empty() {
                        None
                    } else {
                        Some(migration_report.errors.join("; "))
                    },
                );
            }

            if !seeded_fonts.is_empty() {
                logger.info(
                    "fonts",
                    format!("Seeded bundled fonts: {}", seeded_fonts.join(", ")),
                    Some(portable_paths.fonts_dir.display().to_string()),
                );
            }

            logger.info(
                "app",
                "TinySub started (portable mode)",
                Some(format!(
                    "app_root={} writable={} log_file={}",
                    portable_paths.app_root.display(),
                    writable,
                    log_path.display()
                )),
            );

            app.manage(AppState::new(
                portable_paths,
                writable,
                migration_report,
                logger,
            ));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_logs,
            commands::clear_logs,
            commands::get_log_file_path,
            commands::append_client_log,
            commands::get_settings,
            commands::save_settings,
            commands::get_core_dir_path,
            commands::check_for_updates,
            commands::download_ffmpeg_bundle,
            commands::download_tinyasr_bundle,
            commands::restart_app,
            commands::check_ffmpeg_status,
            commands::inspect_media_file,
            commands::extract_preview_frame,
            commands::list_model_packs,
            commands::get_models_dir_path,
            commands::download_model,
            commands::delete_model,
            commands::cancel_active_job,
            commands::transcribe_media,
            commands::resegment_words,
            commands::export_subtitle_file,
            commands::render_video_subtitles,
            commands::get_app_paths,
            commands::open_folder_in_explorer,
            commands::list_fonts,
            commands::import_font,
            commands::delete_font,
            commands::read_font_base64,
            commands::import_subtitle_file,
            commands::import_secondary_subtitle_file,
            commands::save_project,
            commands::list_projects,
            commands::load_project,
            commands::delete_project,
            commands::extract_waveform,
            commands::estimate_render_size,
            commands::batch_add_items,
            commands::batch_get_queue,
            commands::batch_update_item_status,
            commands::batch_remove_item,
            commands::batch_clear_completed,
            commands::batch_cancel_pending,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TinySub");
}
