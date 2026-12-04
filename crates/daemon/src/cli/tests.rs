use super::*;

fn tmp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("xmbuds-cli-{}-{name}", std::process::id()))
}

#[test]
fn read_is_none_for_a_missing_file_and_trims_the_newline() {
    let p = tmp("read");
    let _ = std::fs::remove_file(&p);
    assert_eq!(read(&p).unwrap(), None);
    std::fs::write(&p, "{\"a\":1}\n").unwrap();
    assert_eq!(read(&p).unwrap().as_deref(), Some("{\"a\":1}"));
    let _ = std::fs::remove_file(&p);
}

#[test]
fn pretty_reindents_and_rejects_non_json() {
    assert!(pretty("{\"a\":1}").unwrap().contains("\n  \"a\": 1"));
    assert!(pretty("not json").is_err());
}

#[test]
fn watch_prints_changes_and_the_removal() {
    let p = tmp("watch");
    std::fs::write(&p, "{\"n\":1}\n").unwrap();
    let p2 = p.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        std::fs::write(&p2, "{\"n\":2}\n").unwrap();
        std::thread::sleep(Duration::from_millis(60));
        std::fs::remove_file(&p2).unwrap();
    });
    let mut seen = Vec::new();
    watch(&p, Duration::from_millis(10), |l| {
        seen.push(l.to_string());
        seen.len() < 3
    });
    t.join().unwrap();
    assert_eq!(seen, ["{\"n\":1}", "{\"n\":2}", ABSENT]);
}
