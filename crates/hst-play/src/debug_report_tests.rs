use super::*;

#[test]
fn reports_keep_the_newest() {
    let dir = std::env::temp_dir().join(format!("hst-match-debug-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    for n in 1..=4 {
        std::fs::write(dir.join(format!("2026-12-0{n}_10-00-00.txt")), "x").unwrap();
    }
    std::fs::write(dir.join("notes.md"), "x").unwrap();
    prune(&dir, 2);
    let mut left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, ["2026-12-03_10-00-00.txt", "2026-12-04_10-00-00.txt", "notes.md"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What it can't know is said, not left out: a world with no match, settings or renderer still gives every heading.
#[test]
fn a_bare_header_names_what_it_lacks() {
    let mut w = World::new();
    let s = header(&mut w, "2026-12-03_10-00-00");
    for want in ["match debug report", "Started: 2026-12-03_10-00-00 UTC", "Mode: unknown", "== Graphics ==", "Settings: not loaded", "GPU: unknown", "== Installed mods =="] {
        assert!(s.contains(want), "no {want:?} in:\n{s}");
    }
}

/// A run with no window or arguments (a test, a headless tool) writes no report, and a frame of it opens none.
#[test]
fn a_headless_run_writes_no_report() {
    let mut w = World::new();
    assert!(!wanted(&mut w));
    watch(&mut w);
    assert!(REPORT.lock().unwrap().is_none());
}

#[test]
fn match_clock_reads_minutes_and_seconds() {
    assert_eq!(clock(0), "0:00");
    assert_eq!(clock(754), "12:34");
}

/// B905: the menu mode is named; a match no menu started says so.
#[test]
fn started_from_names_the_menu_mode() {
    assert_eq!(started_from_line(Some("Gauntlet")), "Started from: Gauntlet\n");
    assert!(started_from_line(None).starts_with("Started from: not reported"));
}
