//! Headless Syncoba engine. A job maps either one input to multiple roots or
//! several inputs to distinct children of one root. No operation removes sources.
mod endpoint;
mod journal;
mod watch;
pub use watch::Changes;
mod transfer;
use endpoint::{check_name, Endpoint, Entry};
pub use journal::Journal;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicU8, Ordering},
        Arc,
    },
    time::Duration,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key: String,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Location {
    pub path: String,
    pub server: Option<Server>,
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Operation {
    Copy,
    Backup,
    Compare,
    Verify,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Job {
    pub operation: Operation,
    pub sources: Vec<Location>,
    pub targets: Vec<Location>,
    pub watch: bool,
    pub verify: bool,
    pub exclude: Vec<String>,
    pub limit_mbps: u32,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Route {
    pub from: Location,
    pub to: Location,
    pub folder: String,
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
pub struct Progress {
    pub phase: String,
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    pub processed: u64,
    pub copied: u64,
    pub matched: u64,
    pub differences: u64,
    pub checked: u64,
    pub current: String,
    pub message: String,
    pub speed: f64,
}
#[derive(Clone, Default)]
pub struct Control(Arc<AtomicU8>);
impl Control {
    pub fn pause(&self) {
        self.0.store(1, Ordering::Release)
    }
    pub fn resume(&self) {
        self.0.store(0, Ordering::Release)
    }
    pub fn stop(&self) {
        self.0.store(2, Ordering::Release)
    }
    pub fn state(&self) -> u8 {
        self.0.load(Ordering::Acquire)
    }
    pub fn checkpoint(&self) -> Result<()> {
        while self.state() == 1 {
            std::thread::sleep(Duration::from_millis(100))
        }
        if self.state() == 2 {
            return Err("Cancelled".into());
        }
        Ok(())
    }
}
impl Job {
    pub fn routes(&self) -> Result<Vec<Route>> {
        let many = self.sources.len() > 1;
        if self.sources.is_empty()
            || self.targets.is_empty()
            || (many && self.targets.len() > 1)
            || self.targets.len().max(self.sources.len()) > 8
        {
            return Err(
                "LOC-02 Select one root on at least one side and at most eight routes".into(),
            );
        }
        if self.watch && self.operation != Operation::Backup {
            return Err("JOB-01 Only Backup can watch".into());
        }
        let mut folders = HashSet::new();
        let mut routes = Vec::new();
        for source in &self.sources {
            let folder = if many {
                let base = source
                    .path
                    .trim_end_matches(['/', '\\'])
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or("");
                check_name(base)?;
                if !folders.insert(base.to_lowercase()) {
                    return Err("LOC-03 Two source folders have the same name".into());
                }
                base.to_owned()
            } else {
                String::new()
            };
            for target in &self.targets {
                if target.server.is_some() && source.server.is_some() {
                    return Err("LOC-05 Remote relay is unavailable in 0.1".into());
                }
                routes.push(Route {
                    from: source.clone(),
                    to: target.clone(),
                    folder: folder.clone(),
                })
            }
        }
        Ok(routes)
    }
    pub fn validate(&self) -> Result<()> {
        self.routes()?;
        let mut roots = Vec::new();
        for location in self.sources.iter().chain(&self.targets) {
            let endpoint = Endpoint::connect(location)?;
            let host = location
                .server
                .as_ref()
                .map(|s| (s.host.to_lowercase(), s.port));
            let key = std::path::PathBuf::from(endpoint.root.to_string_lossy().to_lowercase());
            for (peer, other) in &roots {
                if host == *peer
                    && (key.starts_with(other) || std::path::Path::new(other).starts_with(&key))
                {
                    return Err("LOC-02 Locations overlap".into());
                }
            }
            roots.push((host, key));
        }
        Ok(())
    }
    pub fn inspect(&self) -> Result<Vec<Progress>> {
        self.validate()?;
        self.routes()?
            .iter()
            .map(|route| transfer::scan(self, route))
            .collect()
    }
    pub fn execute(
        &self,
        route: &Route,
        control: &Control,
        update: impl FnMut(&Progress),
    ) -> Result<Progress> {
        // Validate the actual pair each time, including after a reconnect.
        let mut pair = self.clone();
        pair.sources = vec![route.from.clone()];
        pair.targets = vec![route.to.clone()];
        pair.validate()?;
        if !self
            .routes()?
            .iter()
            .any(|expected| serde_json::to_value(expected).ok() == serde_json::to_value(route).ok())
        {
            return Err("JOB-01 Route is outside the reviewed plan".into());
        }
        transfer::execute(self, route, control, update)
    }
}
