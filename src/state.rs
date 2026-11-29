//! Shared application state holding the active dataset (`Arc<DataFrame>`),
//! undo history stack, and atomic cancellation flag for background streaming loads.

use crate::dataframe::DataFrame;
use crate::transform::TransformRequest;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub struct DatasetStore {
    pub current: Option<Arc<DataFrame>>,
    pub original: Option<Arc<DataFrame>>,
    pub history: Vec<Arc<DataFrame>>,
    /// Ordered transform recipe replayed when saving/reopening `.rlab` projects.
    pub transform_log: Vec<TransformRequest>,
}

impl DatasetStore {
    pub fn new() -> Self {
        Self {
            current: None,
            original: None,
            history: Vec::new(),
            transform_log: Vec::new(),
        }
    }

    /// Replace active dataset while sharing `Arc` with `original` (zero RAM duplication).
    pub fn set_new(&mut self, df: DataFrame) {
        let arc = Arc::new(df);
        self.original = Some(Arc::clone(&arc));
        self.current = Some(arc);
        self.history.clear();
        self.transform_log.clear();
    }

    /// Push current snapshot to undo history (capped tightly for large datasets).
    pub fn push_and_replace(&mut self, next: DataFrame) {
        let max_history = if next.rows.len() > 100_000 { 3 } else { 15 };
        if let Some(prev) = self.current.take() {
            self.history.push(prev);
            while self.history.len() > max_history {
                self.history.remove(0);
            }
        }
        self.current = Some(Arc::new(next));
    }

    /// Release all loaded data from memory immediately (used on Close Project / Exit).
    pub fn clear(&mut self) {
        self.current = None;
        self.original = None;
        self.history.clear();
        self.transform_log.clear();
    }

    pub fn current_arc(&self) -> Result<Arc<DataFrame>, String> {
        self.current
            .as_ref()
            .map(Arc::clone)
            .ok_or_else(|| "No dataset loaded.".to_string())
    }

    pub fn flags(&self) -> (bool, bool) {
        let can_undo = !self.history.is_empty();
        let is_modified = match (&self.current, &self.original) {
            (Some(c), Some(o)) => !Arc::ptr_eq(c, o),
            _ => false,
        };
        (can_undo, is_modified)
    }
}

pub struct AppState {
    pub store: Mutex<DatasetStore>,
    pub cancel_load: Arc<AtomicBool>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            store: Mutex::new(DatasetStore::new()),
            cancel_load: Arc::new(AtomicBool::new(false)),
        }
    }
}
