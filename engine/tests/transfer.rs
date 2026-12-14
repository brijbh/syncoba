use std::{fs, path::Path};
use syncoba_engine::*;
fn location(path: &Path) -> Location {
    Location {
        path: path.to_str().unwrap().into(),
        server: None,
    }
}
fn fixture() -> (tempfile::TempDir, Job) {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("from");
    let to = dir.path().join("to");
    fs::create_dir_all(from.join("nested")).unwrap();
    fs::create_dir(&to).unwrap();
    fs::write(from.join("nested/hello.txt"), "original").unwrap();
    (
        dir,
        Job {
            operation: Operation::Copy,
            sources: vec![location(&from)],
            targets: vec![location(&to)],
            watch: false,
            verify: true,
            exclude: vec![],
            limit_mbps: 0,
        },
    )
}
fn execute(job: &Job) -> Progress {
    job.execute(&job.routes().unwrap()[0], &Control::default(), |_| {})
        .unwrap()
}
#[test]
fn copy_verify_conflict_backup() {
    let (dir, mut job) = fixture();
    let file = dir.path().join("to/nested/hello.txt");
    assert_eq!(job.inspect().unwrap()[0].bytes, 8);
    assert!(!file.exists());
    assert_eq!(execute(&job).copied, 1);
    assert_eq!(execute(&job).matched, 1);
    fs::write(&file, "modified").unwrap();
    assert_eq!(execute(&job).differences, 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), "modified");
    job.operation = Operation::Verify;
    assert_eq!(execute(&job).differences, 1);
    job.operation = Operation::Backup;
    fs::write(dir.path().join("to/extra"), "keep").unwrap();
    assert_eq!(execute(&job).checked, 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), "original");
    job.operation = Operation::Compare;
    assert_eq!(execute(&job).differences, 1);
}
#[test]
fn reject_overlaps_and_links() {
    let (dir, mut job) = fixture();
    job.targets[0] = location(&dir.path().join("from/nested"));
    assert!(job.validate().is_err());
    #[cfg(unix)]
    {
        job.targets[0] = location(&dir.path().join("to"));
        std::os::unix::fs::symlink(dir.path().join("from"), dir.path().join("to/nested")).unwrap();
        assert!(job.inspect().is_err());
        assert!(job
            .execute(&job.routes().unwrap()[0], &Control::default(), |_| {})
            .is_err());
    }
}
#[test]
fn cancellation_preserves_destination_and_retry_works() {
    let (dir, job) = fixture();
    let control = Control::default();
    let result = job.execute(&job.routes().unwrap()[0], &control, |p| {
        if p.processed > 0 {
            control.stop()
        }
    });
    assert!(result.is_err());
    assert_eq!(
        fs::read_dir(dir.path().join("to/nested")).unwrap().count(),
        0
    );
    assert_eq!(execute(&job).copied, 1);
}
#[test]
fn independent_destinations_and_mapping() {
    let (dir, mut job) = fixture();
    let other = dir.path().join("second");
    fs::create_dir(&other).unwrap();
    job.targets.push(location(&other));
    for route in job.routes().unwrap() {
        job.execute(&route, &Control::default(), |_| {}).unwrap();
    }
    assert!(other.join("nested/hello.txt").exists());
    job.targets.pop();
    job.sources.push(location(&other));
    for route in job.routes().unwrap() {
        job.execute(&route, &Control::default(), |_| {}).unwrap();
    }
    for name in ["from", "second"] {
        assert!(dir
            .path()
            .join("to")
            .join(name)
            .join("nested/hello.txt")
            .exists())
    }
}
#[test]
fn journal_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jobs.db");
    Journal(path.clone()).save(5, "paused").unwrap();
    assert_eq!(Journal(path).history().unwrap(), vec!["paused"]);
}
