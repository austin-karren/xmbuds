//! The daemon against the fake buds, on a paused clock. No Bluetooth.

use std::path::PathBuf;
use std::time::Duration;

use xmbuds_daemon::fake_transport::{FakeTransport, Scenario};
use xmbuds_daemon::session::{Options, run};
use xmbuds_daemon::state_file::StateFile;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xmbuds-sess-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[tokio::test(start_paused = true)]
async fn the_file_holds_the_connected_status_and_is_removed_on_exit() {
    let d = dir("while");
    let mut f = StateFile::new(d.join("xmbuds/status.json"));
    let path = f.path().to_path_buf();
    let seen = std::cell::RefCell::new(None);
    let shutdown = async {
        tokio::time::sleep(Duration::from_secs(5)).await;
        *seen.borrow_mut() = std::fs::read_to_string(&path).ok();
    };
    run(
        FakeTransport::new(Scenario::Connected),
        &mut f,
        Options::default(),
        shutdown,
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(seen.borrow().as_ref().unwrap()).unwrap();
    assert_eq!(v["connected"], true);
    assert_eq!(v["model"], "WF-1000XM6");
    assert_eq!(v["listening_mode"], "ambient");
    assert_eq!(v["ambient_level"], "auto");
    assert_eq!(v["connection"]["codec"], "AAC");
    assert_eq!(v["battery"]["left"]["level"], 85);
    assert_eq!(v["in_use_by_other"], false);
    assert!(!f.path().exists(), "removed on exit");
    let _ = std::fs::remove_dir_all(d);
}

#[tokio::test(start_paused = true)]
async fn lc3_scenario_reports_le_audio() {
    let d = dir("lc3");
    let mut f = StateFile::new(d.join("xmbuds/status.json"));
    let path = f.path().to_path_buf();
    let seen = std::cell::RefCell::new(None);
    let shutdown = async {
        tokio::time::sleep(Duration::from_secs(5)).await;
        *seen.borrow_mut() = std::fs::read_to_string(&path).ok();
    };
    run(
        FakeTransport::new(Scenario::Lc3),
        &mut f,
        Options::default(),
        shutdown,
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(seen.borrow().as_ref().unwrap()).unwrap();
    assert_eq!(v["connection"]["codec"], "LC3");
    let _ = std::fs::remove_dir_all(d);
}

#[tokio::test(start_paused = true)]
async fn busy_link_publishes_in_use_and_backs_off_instead_of_looping() {
    let d = dir("busy");
    let mut f = StateFile::new(d.join("xmbuds/status.json"));
    let path = f.path().to_path_buf();
    let seen = std::cell::RefCell::new(None);
    let shutdown = async {
        tokio::time::sleep(Duration::from_secs(60)).await;
        *seen.borrow_mut() = std::fs::read_to_string(&path).ok();
    };
    let t = run(
        FakeTransport::new(Scenario::Busy),
        &mut f,
        Options::default(),
        shutdown,
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(seen.borrow().as_ref().unwrap()).unwrap();
    assert_eq!(v["in_use_by_other"], true);
    assert_eq!(v["connected"], false);
    // Waits of 2, 4, 8, 16, 30 seconds: at most a handful of opens in 60 s.
    assert!(t.opens >= 3 && t.opens <= 6, "opens = {}", t.opens);
    let _ = std::fs::remove_dir_all(d);
}

#[tokio::test(start_paused = true)]
async fn buds_away_is_not_connected_and_not_in_use() {
    let d = dir("away");
    let mut f = StateFile::new(d.join("xmbuds/status.json"));
    let path = f.path().to_path_buf();
    let seen = std::cell::RefCell::new(None);
    let shutdown = async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        *seen.borrow_mut() = std::fs::read_to_string(&path).ok();
    };
    run(
        FakeTransport::new(Scenario::Away),
        &mut f,
        Options::default(),
        shutdown,
    )
    .await;
    let v: serde_json::Value = serde_json::from_str(seen.borrow().as_ref().unwrap()).unwrap();
    assert_eq!(v["connected"], false);
    assert!(v["in_use_by_other"].is_null());
    let _ = std::fs::remove_dir_all(d);
}

#[tokio::test(start_paused = true)]
async fn a_dropped_link_clears_the_status_then_reconnects() {
    let d = dir("drop");
    let mut f = StateFile::new(d.join("xmbuds/status.json"));
    let path = f.path().to_path_buf();
    let mut t = FakeTransport::new(Scenario::Connected);
    t.schedule_drop(Duration::from_secs(10));
    let seen = std::cell::RefCell::new(Vec::new());
    let shutdown = async {
        // Up by 5 s; dropped at 10 s; the first retry waits 2 s; up again by 20 s.
        tokio::time::sleep(Duration::from_secs(5)).await;
        seen.borrow_mut()
            .push(std::fs::read_to_string(&path).unwrap());
        tokio::time::sleep(Duration::from_secs(6)).await;
        seen.borrow_mut()
            .push(std::fs::read_to_string(&path).unwrap());
        tokio::time::sleep(Duration::from_secs(9)).await;
        seen.borrow_mut()
            .push(std::fs::read_to_string(&path).unwrap());
    };
    let t = run(t, &mut f, Options::default(), shutdown).await;
    let v: Vec<serde_json::Value> = seen
        .borrow()
        .iter()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(v[0]["connected"], true, "up at 5 s");
    assert_eq!(v[1]["connected"], false, "dropped at 11 s");
    assert!(
        v[1]["model"].is_null(),
        "a dropped link forgets its readings"
    );
    assert_eq!(v[2]["connected"], true, "back at 20 s");
    assert_eq!(t.opens, 2);
    let _ = std::fs::remove_dir_all(d);
}

#[tokio::test(start_paused = true)]
async fn a_mode_pushed_by_the_buds_is_published() {
    let d = dir("push");
    let mut f = StateFile::new(d.join("xmbuds/status.json"));
    let path = f.path().to_path_buf();
    let mut t = FakeTransport::new(Scenario::Connected);
    // The buds go to Noise Canceling at 10 s on their own, no request sent.
    t.schedule_push(
        Duration::from_secs(10),
        false,
        &[0x67, 0x19, 1, 1, 0, 0, 20, 0, 0],
    );
    let seen = std::cell::RefCell::new(Vec::new());
    let shutdown = async {
        tokio::time::sleep(Duration::from_secs(5)).await;
        seen.borrow_mut()
            .push(std::fs::read_to_string(&path).unwrap());
        tokio::time::sleep(Duration::from_secs(6)).await;
        seen.borrow_mut()
            .push(std::fs::read_to_string(&path).unwrap());
    };
    run(t, &mut f, Options::default(), shutdown).await;
    let v: Vec<serde_json::Value> = seen
        .borrow()
        .iter()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(v[0]["listening_mode"], "ambient");
    assert_eq!(v[1]["listening_mode"], "noise_canceling");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_daemon_only_sends_get_requests_and_acks() {
    // The session's only senders are `ReadRequest::frame` and `ack_for`; check
    // the source for any other frame builder.
    let src = include_str!("../src/session.rs");
    assert!(!src.contains("device_frame"));
    assert!(!src.contains("pack("));
}
