use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;

use super::*;
use xmbuds_core::Device;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xmbuds-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn path_uses_xdg_state_home_when_absolute() {
    let p = path(Some(OsStr::new("/s")), Some(OsStr::new("/home/u"))).unwrap();
    assert_eq!(p, Path::new("/s/xmbuds/status.json"));
}

#[test]
fn path_falls_back_to_home_for_unset_empty_or_relative() {
    for x in [None, Some(OsStr::new("")), Some(OsStr::new("rel"))] {
        let p = path(x, Some(OsStr::new("/home/u"))).unwrap();
        assert_eq!(p, Path::new("/home/u/.local/state/xmbuds/status.json"));
    }
}

#[test]
fn path_is_none_without_a_usable_home() {
    assert!(path(None, None).is_none());
    assert!(path(None, Some(OsStr::new(""))).is_none());
}

#[test]
fn publish_writes_one_line_with_private_modes() {
    let dir = tmp("write");
    let mut f = StateFile::new(dir.join("xmbuds/status.json"));
    f.publish(&Device::new().status()).unwrap();
    let text = fs::read_to_string(f.path()).unwrap();
    assert!(text.ends_with('\n') && text.matches('\n').count() == 1);
    assert_eq!(
        fs::metadata(f.path()).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(f.path().parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    // No temporary file is left behind.
    let names: Vec<_> = fs::read_dir(f.path().parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, [OsStr::new("status.json")]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_equal_state_writes_nothing() {
    let dir = tmp("equal");
    let mut f = StateFile::new(dir.join("xmbuds/status.json"));
    let s = Device::new().status();
    f.publish(&s).unwrap();
    let t0 = fs::metadata(f.path()).unwrap().modified().unwrap();
    fs::remove_file(f.path()).unwrap();
    // An equal state is dropped, so the removed file stays removed.
    f.publish(&s).unwrap();
    assert!(!f.path().exists());
    let _ = t0;
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_changed_state_replaces_the_file() {
    let dir = tmp("changed");
    let mut f = StateFile::new(dir.join("xmbuds/status.json"));
    let mut dev = Device::new();
    f.publish(&dev.status()).unwrap();
    dev.on_link(xmbuds_core::LinkEvent::Busy);
    f.publish(&dev.status()).unwrap();
    assert!(
        fs::read_to_string(f.path())
            .unwrap()
            .contains("\"in_use_by_other\":true")
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_failed_write_stays_wanted_and_flush_retries_it() {
    let dir = tmp("retry");
    fs::create_dir_all(&dir).unwrap();
    // The state directory's parent is a file, so creating it fails.
    fs::write(dir.join("blocker"), b"x").unwrap();
    let mut f = StateFile::new(dir.join("blocker/xmbuds/status.json"));
    assert!(f.publish(&Device::new().status()).is_err());
    assert!(f.dirty());
    fs::remove_file(dir.join("blocker")).unwrap();
    f.flush().unwrap();
    assert!(!f.dirty());
    assert!(f.path().exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn remove_deletes_the_file_and_a_missing_file_is_fine() {
    let dir = tmp("remove");
    let mut f = StateFile::new(dir.join("xmbuds/status.json"));
    f.publish(&Device::new().status()).unwrap();
    f.remove().unwrap();
    assert!(!f.path().exists());
    f.remove().unwrap();
    let _ = fs::remove_dir_all(dir);
}
