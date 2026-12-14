//! The coordinator holds one active plan. Each destination has an independent
//! control and worker. Rendering polls snapshots, never the filesystem.
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime},
};
use syncoba_engine::{Changes, Control, Job, Journal, Progress, Route};
#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: i64,
    pub job: Job,
    pub plan: Vec<Progress>,
    pub progress: Vec<Progress>,
    pub active: Vec<bool>,
}
struct Active {
    snapshot: Snapshot,
    controls: Vec<Control>,
}
#[derive(Clone)]
pub struct Runtime {
    journal: Journal,
    active: Arc<Mutex<Option<Active>>>,
    reviewed: Arc<Mutex<Option<(String, Vec<Progress>)>>>,
}
impl Runtime {
    pub fn new(journal: Journal) -> Self {
        Self {
            journal,
            active: Default::default(),
            reviewed: Default::default(),
        }
    }
    pub fn inspect(&self, job: Job) -> Result<Vec<Progress>, String> {
        let plan = job.inspect().map_err(diagnostic)?;
        *self.reviewed.lock().unwrap() = Some((serde_json::to_string(&job).unwrap(), plan.clone()));
        Ok(plan)
    }
    pub fn start(&self, job: Job) -> Result<(), String> {
        let mut state = self.active.lock().unwrap();
        if state
            .as_ref()
            .is_some_and(|a| a.snapshot.active.contains(&true))
        {
            return Err("JOB-03 Another job is active".into());
        }
        let (key, plan) = self
            .reviewed
            .lock()
            .unwrap()
            .take()
            .ok_or("JOB-01 Review this plan first")?;
        if key != serde_json::to_string(&job).unwrap() {
            return Err("JOB-01 Settings changed. Check again.".into());
        }
        let routes = job.routes().map_err(diagnostic)?;
        let id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let snapshot = Snapshot {
            id,
            job: job.clone(),
            active: vec![true; routes.len()],
            progress: vec![Progress::default(); routes.len()],
            plan,
        };
        self.save(&snapshot)?;
        let controls: Vec<_> = routes.iter().map(|_| Control::default()).collect();
        *state = Some(Active {
            snapshot,
            controls: controls.clone(),
        });
        for (index, (route, control)) in routes.into_iter().zip(controls).enumerate() {
            let runtime = self.clone();
            let task = job.clone();
            thread::spawn(move || runtime.work(index, route, task, control));
        }
        Ok(())
    }
    fn save(&self, snapshot: &Snapshot) -> Result<(), String> {
        self.journal
            .save(snapshot.id, &serde_json::to_string(snapshot).unwrap())
            .map_err(|_| {
                "JOB-02 Unable to write transfer history. Check available disk space.".into()
            })
    }
    pub fn snapshot(&self) -> Option<Snapshot> {
        let state = self.active.lock().unwrap();
        state.as_ref().map(|a| {
            let mut data = a.snapshot.clone();
            for (i, c) in a.controls.iter().enumerate() {
                if c.state() == 1 && data.active[i] {
                    data.progress[i].phase = "Paused".into()
                }
            }
            data
        })
    }
    pub fn history(&self) -> Result<Vec<Snapshot>, String> {
        let current = self.snapshot();
        self.journal
            .history()
            .map_err(diagnostic)?
            .iter()
            .map(|row| {
                let mut data: Snapshot =
                    serde_json::from_str(row).map_err(|_| "JOB-02 Unreadable history")?;
                if let Some(ref live) = current {
                    if live.id == data.id {
                        return Ok(live.clone());
                    }
                }
                for (i, active) in data.active.iter_mut().enumerate() {
                    if *active {
                        data.progress[i].phase = "Interrupted".into();
                        *active = false
                    }
                }
                Ok(data)
            })
            .collect()
    }
    pub fn action(&self, id: i64, index: usize, action: &str) -> Result<(), String> {
        let state = self.active.lock().unwrap();
        let a = state
            .as_ref()
            .filter(|a| a.snapshot.id == id)
            .ok_or("JOB-01 Job changed")?;
        let control = a.controls.get(index).ok_or("JOB-01 Unknown destination")?;
        match action {
            "pause" => control.pause(),
            "resume" => control.resume(),
            "stop" => control.stop(),
            _ => return Err("JOB-01 Unknown action".into()),
        }
        Ok(())
    }
    fn update(&self, index: usize, p: &Progress, finished: bool, persist: bool) {
        let mut state = self.active.lock().unwrap();
        let a = state.as_mut().unwrap();
        a.snapshot.progress[index] = p.clone();
        a.snapshot.active[index] = !finished;
        if persist {
            if let Err(message) = self.save(&a.snapshot) {
                a.snapshot.progress[index].message = message;
                a.controls[index].stop()
            }
        }
    }
    fn work(&self, index: usize, route: Route, job: Job, control: Control) {
        let changes = job.watch.then(|| Changes::new(&route.from));
        let mut last = Progress::default();
        let mut failures = 0;
        loop {
            if control.checkpoint().is_err() {
                break;
            }
            let mut shown = Instant::now();
            let mut saved = Instant::now();
            let result = job.execute(&route, &control, |p| {
                if shown.elapsed() >= Duration::from_millis(150) || p.phase == "Scanning" {
                    last = p.clone();
                    let save = saved.elapsed() >= Duration::from_secs(3);
                    self.update(index, p, false, save);
                    if save {
                        saved = Instant::now()
                    }
                    shown = Instant::now()
                }
            });
            match result {
                Ok(mut p) => {
                    failures = 0;
                    if let Some(ref watcher) = changes {
                        p.phase = "Watching".into();
                        last = p;
                        self.update(index, &last, false, true);
                        if watcher.wait(&control).is_err() {
                            break;
                        }
                    } else {
                        self.update(index, &p, true, true);
                        return;
                    }
                }
                Err(error) => {
                    if control.state() == 2 {
                        break;
                    }
                    let message = diagnostic(error);
                    let retry = message.starts_with("NET-01") && (job.watch || failures < 3);
                    last.phase = if retry { "Reconnecting" } else { "Failed" }.into();
                    last.message = message;
                    self.update(index, &last, !retry, true);
                    if !retry {
                        return;
                    }
                    failures += 1;
                    for _ in 0..(10 << failures.min(5)) {
                        if control.state() == 2 {
                            break;
                        }
                        thread::sleep(Duration::from_millis(200));
                    }
                }
            }
        }
        last.phase = "Stopped".into();
        self.update(index, &last, true, true);
    }
}
fn diagnostic(error: Box<dyn std::error::Error + Send + Sync>) -> String {
    use std::io::ErrorKind::*;
    if let Some(io) = error.downcast_ref::<std::io::Error>() {
        let code = match io.kind() {
            PermissionDenied => "AUTH-02 Check access permissions",
            StorageFull => "CAP-01 Free space and retry",
            ConnectionRefused | ConnectionAborted | ConnectionReset | NotConnected | TimedOut
            | BrokenPipe | NetworkUnreachable | HostUnreachable => "NET-01 Check the connection",
            _ => "FILE-01 Check the path and retry",
        };
        return format!("{code} ({io})");
    }
    let text = error.to_string();
    if text.starts_with('[') {
        format!("NET-01 SFTP operation failed: {text}")
    } else {
        text
    }
}
