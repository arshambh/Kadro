use crate::models::{ProjectState, ProjectSummary};
use std::fs;
use std::path::Path;

pub fn validate_project_id(id: &str) -> Result<&str, String> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(format!(
            "Invalid project id '{id}': only [A-Za-z0-9_-] characters are allowed"
        ));
    }
    Ok(id)
}

fn summary_from_state(project: &ProjectState) -> ProjectSummary {
    ProjectSummary {
        id: project.id.clone(),
        name: project.name.clone(),
        media_path: project.media_path.clone(),
        media_file_name: project.media_file_name.clone(),
        cue_count: project.cues.len(),
        updated_at_ms: project.updated_at_ms,
    }
}

pub fn save_project_atomic(
    projects_dir: &Path,
    project: &ProjectState,
) -> Result<ProjectSummary, String> {
    let id = validate_project_id(&project.id)?;

    fs::create_dir_all(projects_dir).map_err(|e| {
        format!(
            "Failed to create projects directory {}: {e}",
            projects_dir.display()
        )
    })?;

    let json = serde_json::to_vec_pretty(project)
        .map_err(|e| format!("Failed to serialize project '{id}': {e}"))?;

    let tmp_path = projects_dir.join(format!("{id}.json.tmp"));
    let final_path = projects_dir.join(format!("{id}.json"));

    fs::write(&tmp_path, json).map_err(|e| {
        format!(
            "Failed to write temporary project file {}: {e}",
            tmp_path.display()
        )
    })?;

    if let Err(e) = fs::rename(&tmp_path, &final_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "Failed to finalize project file {}: {e}",
            final_path.display()
        ));
    }

    Ok(summary_from_state(project))
}

pub fn list_projects_in_dir(projects_dir: &Path) -> Result<Vec<ProjectSummary>, String> {
    if !projects_dir.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(projects_dir).map_err(|e| {
        format!(
            "Failed to read projects directory {}: {e}",
            projects_dir.display()
        )
    })?;

    let mut summaries = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if file_name.ends_with(".tmp")
            || !path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            continue;
        }

        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let Ok(project) = serde_json::from_slice::<ProjectState>(&bytes) else {
            continue;
        };
        summaries.push(summary_from_state(&project));
    }

    summaries.sort_by(|a, b| {
        b.updated_at_ms
            .cmp(&a.updated_at_ms)
            .then_with(|| a.id.cmp(&b.id))
    });

    Ok(summaries)
}

pub fn load_project_by_id(projects_dir: &Path, id: &str) -> Result<ProjectState, String> {
    let valid_id = validate_project_id(id)?;
    let path = projects_dir.join(format!("{valid_id}.json"));
    let bytes = fs::read(&path)
        .map_err(|e| format!("Failed to read project '{valid_id}' at {}: {e}", path.display()))?;
    serde_json::from_slice::<ProjectState>(&bytes)
        .map_err(|e| format!("Failed to parse project '{valid_id}': {e}"))
}

pub fn delete_project_by_id(projects_dir: &Path, id: &str) -> Result<(), String> {
    let valid_id = validate_project_id(id)?;
    let path = projects_dir.join(format!("{valid_id}.json"));
    let tmp_path = projects_dir.join(format!("{valid_id}.json.tmp"));

    if !path.is_file() {
        return Err(format!("Project '{valid_id}' not found"));
    }

    fs::remove_file(&path)
        .map_err(|e| format!("Failed to delete project '{valid_id}': {e}"))?;
    let _ = fs::remove_file(&tmp_path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CueDir, QualitySettings, SubtitleCue, SubtitleStyle};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "tinysub_projects_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn sample_project(id: &str, name: &str, updated_at_ms: u64) -> ProjectState {
        ProjectState {
            id: id.to_string(),
            name: name.to_string(),
            media_path: Some(format!("/videos/{id}.mp4")),
            media_file_name: Some(format!("{id}.mp4")),
            detected_language: Some("fa".to_string()),
            updated_at_ms,
            cues: vec![SubtitleCue {
                index: 1,
                start_ms: 0,
                end_ms: 1500,
                text: "سلام دنیا".to_string(),
                words: Vec::new(),
                dir: CueDir::Rtl,
                secondary_text: Some("Hello world".to_string()),
                secondary_dir: Some(CueDir::Ltr),
            }],
            raw_words: Vec::new(),
            style: SubtitleStyle::default(),
            quality: QualitySettings::default(),
            context_phrases: vec!["TinySub".to_string()],
        }
    }

    #[test]
    fn atomic_save_list_sorted_load_and_delete() {
        let dir = make_temp_dir("crud");
        let p1 = sample_project("proj_alpha-1", "Alpha", 1000);
        let p2 = sample_project("proj_beta_2", "Beta", 3000);
        let p3 = sample_project("proj_gamma-3", "Gamma", 2000);

        let s1 = save_project_atomic(&dir, &p1).expect("save p1");
        assert_eq!(s1.cue_count, 1);
        assert!(!dir.join("proj_alpha-1.json.tmp").exists());
        assert!(dir.join("proj_alpha-1.json").is_file());

        save_project_atomic(&dir, &p2).expect("save p2");
        save_project_atomic(&dir, &p3).expect("save p3");

        // Stray .tmp file must be ignored by listing
        fs::write(dir.join("incomplete.json.tmp"), b"{bad").unwrap();

        let listed = list_projects_in_dir(&dir).expect("list projects");
        assert_eq!(listed.len(), 3);
        assert_eq!(listed[0].id, "proj_beta_2");
        assert_eq!(listed[1].id, "proj_gamma-3");
        assert_eq!(listed[2].id, "proj_alpha-1");

        // Load round-trip
        let loaded = load_project_by_id(&dir, "proj_gamma-3").expect("load p3");
        assert_eq!(loaded.name, "Gamma");
        assert_eq!(loaded.cues.len(), 1);
        assert_eq!(loaded.cues[0].text, "سلام دنیا");
        assert_eq!(loaded.cues[0].secondary_text.as_deref(), Some("Hello world"));
        assert_eq!(loaded.context_phrases, vec!["TinySub".to_string()]);

        // Overwrite existing project cleanly
        let mut p1_updated = p1.clone();
        p1_updated.updated_at_ms = 5000;
        p1_updated.name = "Alpha Updated".to_string();
        save_project_atomic(&dir, &p1_updated).expect("overwrite p1");
        let listed_after = list_projects_in_dir(&dir).expect("list after overwrite");
        assert_eq!(listed_after[0].id, "proj_alpha-1");
        assert_eq!(listed_after[0].name, "Alpha Updated");

        // Delete
        delete_project_by_id(&dir, "proj_beta_2").expect("delete p2");
        assert!(!dir.join("proj_beta_2.json").exists());
        assert!(load_project_by_id(&dir, "proj_beta_2").is_err());
        assert!(delete_project_by_id(&dir, "proj_beta_2").is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_invalid_and_traversal_project_ids() {
        let dir = make_temp_dir("invalid_ids");
        let bad_ids = [
            "",
            ".",
            "..",
            "../evil",
            "foo/bar",
            "foo\\bar",
            "id with space",
            "bad.id",
            "bad\0id",
        ];

        for bad in bad_ids {
            let proj = sample_project(bad, "Bad", 100);
            assert!(save_project_atomic(&dir, &proj).is_err(), "id={bad}");
            assert!(load_project_by_id(&dir, bad).is_err(), "id={bad}");
            assert!(delete_project_by_id(&dir, bad).is_err(), "id={bad}");
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
