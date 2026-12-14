//! Optional loopback test. Launch with scripts/test-sftp.sh.
use std::{env, fs};
use syncoba_engine::*;
#[test]
#[ignore = "requires the disposable loopback server"]
fn roundtrip() {
    let root = tempfile::tempdir().unwrap();
    let local = Location {
        path: root.path().to_str().unwrap().to_owned(),
        server: None,
    };
    let remote = Location {
        path: "/".into(),
        server: Some(Server {
            host: "127.0.0.1".into(),
            port: env::var("TEST_SFTP_PORT").unwrap().parse().unwrap(),
            user: "test".into(),
            key: env::var("TEST_SFTP_KEY").unwrap(),
        }),
    };
    let file = root.path().join("hello.txt");
    fs::write(&file, "hello").unwrap();
    let mut job = Job {
        sources: vec![local],
        targets: vec![remote],
        operation: Operation::Copy,
        watch: false,
        verify: true,
        exclude: vec![],
        limit_mbps: 0,
    };
    let transfer = |job: &Job| {
        job.inspect().unwrap();
        job.execute(&job.routes().unwrap()[0], &Control::default(), |_| {})
            .unwrap()
    };
    assert_eq!(transfer(&job).copied, 1);
    fs::remove_file(&file).unwrap();
    std::mem::swap(&mut job.sources, &mut job.targets);
    assert_eq!(transfer(&job).checked, 1);
    assert_eq!(fs::read_to_string(file).unwrap(), "hello");
}
