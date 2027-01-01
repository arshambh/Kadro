use crate::models::{BatchActionMode, BatchItemState, BatchQueueItem};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct BatchQueue {
    items: Vec<BatchQueueItem>,
    next_seq: u64,
}

impl BatchQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> Vec<BatchQueueItem> {
        self.items.clone()
    }

    pub fn enqueue(
        &mut self,
        paths: Vec<String>,
        output_dir: Option<&Path>,
        action: BatchActionMode,
    ) -> Vec<BatchQueueItem> {
        let mut used_outputs: HashSet<PathBuf> = self
            .items
            .iter()
            .filter_map(|item| item.output_path.as_ref().map(PathBuf::from))
            .collect();

        let mut active_inputs: HashSet<(String, bool)> = self
            .items
            .iter()
            .filter(|item| {
                !matches!(
                    item.status,
                    BatchItemState::Done | BatchItemState::Error | BatchItemState::Cancelled
                )
            })
            .map(|item| {
                (
                    item.input_path.clone(),
                    item.action == BatchActionMode::TranscribeAndRender,
                )
            })
            .collect();

        let mut added = Vec::new();
        for raw_path in paths {
            let trimmed = raw_path.trim();
            if trimmed.is_empty() {
                continue;
            }
            let input_path = trimmed.to_string();
            let action_key = action == BatchActionMode::TranscribeAndRender;
            if !active_inputs.insert((input_path.clone(), action_key)) {
                continue;
            }

            let in_path = Path::new(&input_path);
            let file_name = in_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| input_path.clone());

            let out_path = build_collision_free_output_path(
                in_path,
                output_dir,
                action,
                &mut used_outputs,
            );

            self.next_seq += 1;
            let item = BatchQueueItem {
                id: format!("batch-{}", self.next_seq),
                input_path,
                file_name,
                output_path: Some(out_path.to_string_lossy().to_string()),
                action,
                status: BatchItemState::Pending,
                progress_pct: 0.0,
                message: None,
                error: None,
            };
            self.items.push(item.clone());
            added.push(item);
        }

        added
    }

    pub fn next_pending(&self) -> Option<usize> {
        self.items
            .iter()
            .position(|item| item.status == BatchItemState::Pending)
    }

    pub fn update_status(
        &mut self,
        id: &str,
        status: BatchItemState,
        progress_pct: f32,
        message: Option<String>,
        error: Option<String>,
    ) -> bool {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return false;
        };
        item.status = status;
        item.progress_pct = progress_pct.clamp(0.0, 100.0);
        item.message = message;
        item.error = error;
        true
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let Some(idx) = self.items.iter().position(|item| item.id == id) else {
            return false;
        };
        self.items.remove(idx);
        true
    }

    pub fn clear_completed(&mut self) {
        self.items.retain(|item| {
            !matches!(
                item.status,
                BatchItemState::Done | BatchItemState::Error | BatchItemState::Cancelled
            )
        });
    }

    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        if from >= self.items.len() || to >= self.items.len() {
            return false;
        }
        if from == to {
            return true;
        }
        let item = self.items.remove(from);
        self.items.insert(to, item);
        true
    }

    pub fn cancel_remaining(&mut self) {
        for item in &mut self.items {
            if item.status == BatchItemState::Pending {
                item.status = BatchItemState::Cancelled;
            }
        }
    }

    pub fn summary(&self) -> (usize, usize, usize, usize) {
        let mut done = 0usize;
        let mut failed = 0usize;
        let mut pending = 0usize;

        for item in &self.items {
            match item.status {
                BatchItemState::Done => done += 1,
                BatchItemState::Error => failed += 1,
                BatchItemState::Pending => pending += 1,
                _ => {}
            }
        }

        (done, failed, pending, self.items.len())
    }
}

fn build_collision_free_output_path(
    input_path: &Path,
    output_dir: Option<&Path>,
    action: BatchActionMode,
    used_outputs: &mut HashSet<PathBuf>,
) -> PathBuf {
    let target_dir = output_dir
        .filter(|d| !d.as_os_str().is_empty())
        .or_else(|| input_path.parent().filter(|p| !p.as_os_str().is_empty()))
        .unwrap_or_else(|| Path::new("."));

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("output");

    let (suffix, ext) = match action {
        BatchActionMode::TranscribeAndRender => ("_sub", "mp4"),
        BatchActionMode::TranscribeAndSrt => ("", "srt"),
    };

    let mut candidate = target_dir.join(format!("{stem}{suffix}.{ext}"));
    if !used_outputs.contains(&candidate) && !candidate.exists() && candidate != input_path {
        used_outputs.insert(candidate.clone());
        return candidate;
    }

    let mut counter = 2usize;
    loop {
        candidate = target_dir.join(format!("{stem}{suffix}_{counter}.{ext}"));
        if !used_outputs.contains(&candidate) && !candidate.exists() && candidate != input_path {
            used_outputs.insert(candidate.clone());
            return candidate;
        }
        counter += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "tinysub_batch_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn enqueue_builds_collision_free_paths_and_runs_sequentially() {
        let dir = make_temp_dir("seq");
        let out_dir = dir.join("out");
        fs::create_dir_all(&out_dir).unwrap();
        // Pre-existing file collides with first output
        fs::write(out_dir.join("clip1_sub.mp4"), b"existing").unwrap();

        let mut queue = BatchQueue::new();
        let added = queue.enqueue(
            vec![
                dir.join("clip1.mp4").to_string_lossy().to_string(),
                dir.join("clip2.mp4").to_string_lossy().to_string(),
                // Duplicate active path should be skipped
                dir.join("clip1.mp4").to_string_lossy().to_string(),
            ],
            Some(&out_dir),
            BatchActionMode::TranscribeAndRender,
        );
        assert_eq!(added.len(), 2);
        assert_eq!(
            added[0].output_path.as_deref(),
            Some(out_dir.join("clip1_sub_2.mp4").to_string_lossy().as_ref())
        );
        assert_eq!(
            added[1].output_path.as_deref(),
            Some(out_dir.join("clip2_sub.mp4").to_string_lossy().as_ref())
        );
        assert_eq!(queue.summary(), (0, 0, 2, 2));

        // Strict sequential next_pending
        let idx0 = queue.next_pending().expect("first pending");
        assert_eq!(idx0, 0);
        let id0 = queue.items()[idx0].id.clone();
        assert!(queue.update_status(
            &id0,
            BatchItemState::Transcribing,
            45.0,
            Some("Transcribing".to_string()),
            None,
        ));
        // Item 0 is now Transcribing, so next_pending points to item 1
        assert_eq!(queue.next_pending(), Some(1));

        // Item 0 fails -> error isolation does not stop item 1
        assert!(queue.update_status(
            &id0,
            BatchItemState::Error,
            45.0,
            None,
            Some("boom".to_string()),
        ));
        assert_eq!(queue.summary(), (0, 1, 1, 2));

        let idx1 = queue.next_pending().expect("second pending");
        let id1 = queue.items()[idx1].id.clone();
        assert!(queue.update_status(&id1, BatchItemState::Done, 100.0, None, None));
        assert_eq!(queue.next_pending(), None);
        assert_eq!(queue.summary(), (1, 1, 0, 2));

        // Re-enqueuing an already finished path is allowed and gets a collision-free name
        let srt_added = queue.enqueue(
            vec![dir.join("clip2.mp4").to_string_lossy().to_string()],
            None,
            BatchActionMode::TranscribeAndSrt,
        );
        assert_eq!(srt_added.len(), 1);
        assert_eq!(
            srt_added[0].output_path.as_deref(),
            Some(dir.join("clip2.srt").to_string_lossy().as_ref())
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_remaining_reorder_remove_and_clear_completed() {
        let mut queue = BatchQueue::new();
        let added = queue.enqueue(
            vec![
                "a.mp4".to_string(),
                "b.mp4".to_string(),
                "c.mp4".to_string(),
                "d.mp4".to_string(),
            ],
            None,
            BatchActionMode::TranscribeAndSrt,
        );
        assert_eq!(added.len(), 4);

        // Reorder d.mp4 (index 3) to index 1
        assert!(queue.reorder(3, 1));
        assert!(!queue.reorder(99, 0));
        let ordered_names: Vec<_> = queue.items().into_iter().map(|i| i.file_name).collect();
        assert_eq!(ordered_names, vec!["a.mp4", "d.mp4", "b.mp4", "c.mp4"]);

        let a_id = queue.items()[0].id.clone();
        let d_id = queue.items()[1].id.clone();
        let b_id = queue.items()[2].id.clone();
        let c_id = queue.items()[3].id.clone();

        queue.update_status(&a_id, BatchItemState::Done, 100.0, None, None);
        queue.update_status(
            &d_id,
            BatchItemState::Error,
            20.0,
            None,
            Some("failed".to_string()),
        );

        // Cancel remaining pending items without touching Done or Error
        queue.cancel_remaining();
        let items = queue.items();
        assert_eq!(items[0].status, BatchItemState::Done);
        assert_eq!(items[1].status, BatchItemState::Error);
        assert_eq!(items[2].status, BatchItemState::Cancelled);
        assert_eq!(items[3].status, BatchItemState::Cancelled);
        assert_eq!(queue.next_pending(), None);

        // Remove one item explicitly
        assert!(queue.remove(&b_id));
        assert!(!queue.remove(&b_id));
        assert_eq!(queue.items().len(), 3);

        // Enqueue a fresh pending item, then clear_completed should keep only the pending item
        queue.enqueue(
            vec!["e.mp4".to_string()],
            None,
            BatchActionMode::TranscribeAndRender,
        );
        queue.clear_completed();
        let remaining: Vec<_> = queue.items().into_iter().map(|i| i.file_name).collect();
        assert_eq!(remaining, vec!["e.mp4"]);
        assert!(!queue.items().iter().any(|i| i.id == c_id));
    }
}
