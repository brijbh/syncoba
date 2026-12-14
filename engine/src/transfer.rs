//! Stream a directory at a time. Staged files live next to their final names.
//! A retry checks already published contents before writing any new bytes.
use super::*;
use std::{io::Read, time::Instant};
fn join(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}
fn walk(
    source: &Endpoint,
    root: &str,
    job: &Job,
    control: &Control,
    visit: &mut impl FnMut(&str, Entry) -> Result<()>,
) -> Result<()> {
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        control.checkpoint()?;
        let mut seen = HashSet::new();
        for name in source.list(&dir)? {
            if job.exclude.iter().any(|excluded| excluded == &name) {
                continue;
            }
            control.checkpoint()?;
            if !seen.insert(name.to_lowercase()) {
                return Err("LOC-03 Case collision".into());
            }
            let relative = join(&dir, &name);
            let kind = source
                .kind(&relative)?
                .ok_or("FILE-01 Source changed during scan")?;
            if kind == Entry::Folder {
                stack.push(relative.clone())
            }
            visit(&relative, kind)?;
        }
    }
    Ok(())
}
pub fn scan(job: &Job, route: &Route) -> Result<Progress> {
    let src = Endpoint::connect(&route.from)?;
    let dst = Endpoint::connect(&route.to)?;
    let mut result = Progress {
        phase: "Ready".into(),
        ..Default::default()
    };
    let mut needed = 0;
    let writes = matches!(job.operation, Operation::Copy | Operation::Backup);
    if !route.folder.is_empty() && matches!(dst.kind(&route.folder)?, Some(Entry::File(_))) {
        return Err("LOC-03 Output folder is a file".into());
    }
    walk(&src, "", job, &Control::default(), &mut |path, kind| {
        let output = join(&route.folder, path);
        let existing = dst.kind(&output)?;
        match kind {
            Entry::Folder => {
                result.folders += 1;
                if writes && matches!(existing, Some(Entry::File(_))) {
                    return Err("LOC-03 File blocks folder".into());
                }
            }
            Entry::File(bytes) => {
                result.files += 1;
                result.bytes += bytes;
                if existing.is_none() {
                    needed += bytes
                }
                if existing.is_some() && existing != Some(Entry::File(bytes)) {
                    result.differences += 1
                }
                if writes && existing == Some(Entry::Folder) {
                    return Err("LOC-03 Folder blocks file".into());
                }
            }
        }
        Ok(())
    })?;
    if writes && dst.remote.is_none() && fs2::available_space(&dst.root)? < needed {
        return Err("CAP-01 Insufficient destination space".into());
    }
    if dst.remote.is_some() {
        result.message = "Remote quota unknown".into()
    }
    Ok(result)
}
fn digest(endpoint: &Endpoint, path: &str, control: &Control) -> Result<blake3::Hash> {
    let mut reader = endpoint.reader(path)?;
    let mut hash = blake3::Hasher::new();
    let mut buffer = vec![0; 256 * 1024];
    loop {
        control.checkpoint()?;
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(hash.finalize())
}
struct CopyTask<'a> {
    src: &'a Endpoint,
    dst: &'a Endpoint,
    control: &'a Control,
    job: &'a Job,
    started: Instant,
    written: u64,
}
impl CopyTask<'_> {
    fn file(
        &mut self,
        path: &str,
        output: &str,
        size: u64,
        p: &mut Progress,
        notify: &mut impl FnMut(&Progress),
    ) -> Result<()> {
        let existing = self.dst.kind(output)?;
        let mut original = None;
        if let Some(Entry::File(other)) = existing {
            if size == other {
                let previous = digest(self.dst, output, self.control)?;
                if digest(self.src, path, self.control)? == previous {
                    p.matched += 1;
                    p.checked += 1;
                    p.processed += size;
                    return Ok(());
                }
                original = Some(previous)
            }
        }
        if matches!(self.job.operation, Operation::Compare | Operation::Verify)
            || (existing.is_some() && self.job.operation == Operation::Copy)
        {
            p.differences += 1;
            p.processed += size;
            if p.message.is_empty() {
                p.message = format!("FILE-02 Missing or different: {output}")
            }
            return Ok(());
        }
        if existing == Some(Entry::Folder) {
            return Err("LOC-03 Destination is a directory".into());
        }
        if existing.is_some() && original.is_none() {
            original = Some(digest(self.dst, output, self.control)?)
        }
        let parent = output.rsplit_once('/').map_or("", |v| v.0);
        let token = tempfile::Builder::new().prefix("syncoba-").tempfile()?;
        let staging = join(
            parent,
            &format!(
                ".{}.part",
                token.path().file_name().unwrap().to_string_lossy()
            ),
        );
        let mut writer = self.dst.writer(&staging)?;
        let result = (|| {
            let mut reader = self.src.reader(path)?;
            let mut buffer = vec![0; 1024 * 1024];
            let mut hash = blake3::Hasher::new();
            let mut length = 0;
            let mut unit = 64 * 1024;
            let mut best_rate = 0.;
            loop {
                self.control.checkpoint()?;
                let sample = Instant::now();
                let n = reader.read(&mut buffer[..unit])?;
                if n == 0 {
                    break;
                }
                writer.append(&buffer[..n])?;
                hash.update(&buffer[..n]);
                length += n as u64;
                self.written += n as u64;
                p.processed += n as u64;
                // Ramp the request size while useful throughput improves.
                let rate = n as f64 / sample.elapsed().as_secs_f64().max(0.000001);
                if rate > best_rate * 0.95 && n == unit {
                    unit = (unit * 2).min(buffer.len());
                    best_rate = rate
                }
                if self.job.limit_mbps > 0 {
                    let due = self.written as f64 / (self.job.limit_mbps as f64 * 1_000_000.);
                    while self.started.elapsed().as_secs_f64() < due {
                        self.control.checkpoint()?;
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
                p.speed = self.written as f64 / self.started.elapsed().as_secs_f64().max(0.001);
                notify(p);
            }
            writer.finish()?;
            if length != size || self.src.kind(path)? != Some(Entry::File(size)) {
                return Err("FILE-01 Source changed".into());
            }
            if self.job.verify || existing.is_some() {
                p.phase = "Verifying".into();
                notify(p);
                let expected = hash.finalize();
                if digest(self.dst, &staging, self.control)? != expected {
                    return Err("DATA-01 Staged file verification failed".into());
                }
                if digest(self.src, path, self.control)? != expected {
                    return Err("FILE-01 Source changed during copy".into());
                }
                p.checked += 1;
            }
            self.control.checkpoint()?;
            if self.dst.kind(output)? != existing {
                return Err("JOB-01 Destination changed".into());
            }
            if let Some(previous) = original {
                if digest(self.dst, output, self.control)? != previous {
                    return Err("FILE-02 Destination edited during copy".into());
                }
            }
            self.dst.publish(&staging, output, existing.is_some())?;
            p.copied += 1;
            Ok(())
        })();
        if result.is_err() {
            self.dst.discard(&staging)
        }
        result
    }
}
pub fn execute(
    job: &Job,
    route: &Route,
    control: &Control,
    mut notify: impl FnMut(&Progress),
) -> Result<Progress> {
    let mut p = Progress {
        phase: "Scanning".into(),
        ..Default::default()
    };
    notify(&p);
    let src = Endpoint::connect(&route.from)?;
    let dst = Endpoint::connect(&route.to)?;
    let writes = matches!(job.operation, Operation::Copy | Operation::Backup);
    let mut worker = CopyTask {
        src: &src,
        dst: &dst,
        control,
        job,
        started: Instant::now(),
        written: 0,
    };
    control.checkpoint()?;
    if !route.folder.is_empty() {
        match dst.kind(&route.folder)? {
            None if writes => dst.mkdir(&route.folder)?,
            Some(Entry::File(_)) => return Err("LOC-03 Destination is a file".into()),
            _ => {}
        }
    }
    walk(&src, "", job, control, &mut |path, kind| {
        let output = join(&route.folder, path);
        p.current = path.to_owned();
        p.phase = format!("{:?}", job.operation);
        match kind {
            Entry::Folder => {
                p.folders += 1;
                match dst.kind(&output)? {
                    None if writes => dst.mkdir(&output)?,
                    Some(Entry::Folder) => {}
                    _ if writes => return Err("LOC-03 File blocks folder".into()),
                    _ => p.differences += 1,
                }
            }
            Entry::File(size) => {
                p.files += 1;
                p.bytes += size;
                worker.file(path, &output, size, &mut p, &mut notify)?;
            }
        }
        notify(&p);
        Ok(())
    })?;
    // Compare reports extra destination entries without modifying either side.
    if job.operation == Operation::Compare
        && (route.folder.is_empty() || dst.kind(&route.folder)? == Some(Entry::Folder))
    {
        walk(&dst, &route.folder, job, control, &mut |path, _| {
            let relative = if route.folder.is_empty() {
                path
            } else {
                &path[route.folder.len() + 1..]
            };
            if src.kind(relative)?.is_none() {
                p.differences += 1
            }
            Ok(())
        })?;
    }
    p.phase = if p.differences > 0 {
        "Differences"
    } else {
        "Complete"
    }
    .into();
    p.current.clear();
    notify(&p);
    Ok(p)
}
