//! Collapse bursts to a single dirty flag. File contents and filenames are
//! never queued. A periodic reconciliation also handles remote polling.
use super::*;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
pub struct Changes {
    dirty: Arc<AtomicBool>,
    _watcher: Option<RecommendedWatcher>,
}
impl Changes {
    pub fn new(location: &Location) -> Self {
        let dirty = Arc::new(AtomicBool::new(false));
        let signal = dirty.clone();
        let watcher = if location.server.is_some() {
            None
        } else {
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if !matches!(event,Ok(ref change) if change.kind.is_access()) {
                    signal.store(true, Ordering::Release)
                }
            })
            .and_then(|mut watcher| {
                watcher.watch(Path::new(&location.path), RecursiveMode::Recursive)?;
                Ok(watcher)
            })
            .ok()
        };
        Self {
            dirty,
            _watcher: watcher,
        }
    }
    pub fn wait(&self, control: &Control) -> Result<()> {
        let started = Instant::now();
        let mut latest = None;
        loop {
            control.checkpoint()?;
            if self.dirty.swap(false, Ordering::AcqRel) {
                latest = Some(Instant::now())
            }
            if started.elapsed() >= Duration::from_secs(120)
                || latest.is_some_and(|t| t.elapsed() >= Duration::from_secs(3))
            {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(200))
        }
    }
}
