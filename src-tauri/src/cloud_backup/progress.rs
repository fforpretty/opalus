//! In-memory progress for cloud backup upload/download (frontend polling).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CloudBackupProgress {
    pub phase: String,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub active: bool,
    pub message: String,
}

impl Default for CloudBackupProgress {
    fn default() -> Self {
        Self {
            phase: "idle".into(),
            done_bytes: 0,
            total_bytes: 0,
            active: false,
            message: String::new(),
        }
    }
}

#[derive(Clone, Default)]
pub struct ProgressSink {
    inner: Arc<ProgressInner>,
}

struct ProgressInner {
    phase: Mutex<String>,
    message: Mutex<String>,
    done: AtomicU64,
    total: AtomicU64,
    active: AtomicBool,
    cancelled: AtomicBool,
}

impl Default for ProgressInner {
    fn default() -> Self {
        Self {
            phase: Mutex::new("idle".into()),
            message: Mutex::new(String::new()),
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            active: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
        }
    }
}

impl ProgressSink {
    pub fn begin(&self, phase: &str, message: &str) {
        if let Ok(mut p) = self.inner.phase.lock() {
            *p = phase.to_string();
        }
        if let Ok(mut m) = self.inner.message.lock() {
            *m = message.to_string();
        }
        self.inner.done.store(0, Ordering::Relaxed);
        self.inner.total.store(0, Ordering::Relaxed);
        self.inner.cancelled.store(false, Ordering::Relaxed);
        self.inner.active.store(true, Ordering::Relaxed);
    }

    pub fn set_total(&self, total: u64) {
        self.inner.total.store(total, Ordering::Relaxed);
    }

    pub fn set_done(&self, done: u64) {
        self.inner.done.store(done, Ordering::Relaxed);
    }

    pub fn finish(&self) {
        self.inner.active.store(false, Ordering::Relaxed);
        if let Ok(mut p) = self.inner.phase.lock() {
            *p = "idle".into();
        }
    }

    pub fn cancel(&self) {
        self.inner.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::Relaxed)
    }

    pub fn snapshot(&self) -> CloudBackupProgress {
        CloudBackupProgress {
            phase: self
                .inner
                .phase
                .lock()
                .map(|p| p.clone())
                .unwrap_or_else(|_| "idle".into()),
            message: self
                .inner
                .message
                .lock()
                .map(|m| m.clone())
                .unwrap_or_default(),
            done_bytes: self.inner.done.load(Ordering::Relaxed),
            total_bytes: self.inner.total.load(Ordering::Relaxed),
            active: self.inner.active.load(Ordering::Relaxed),
        }
    }
}
