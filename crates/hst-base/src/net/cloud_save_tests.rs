use super::*;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;

fn files(pairs: &[(&str, &str)]) -> Files {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("hst-cloud-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A blob opens with the same account's key only, and the box name gives away neither the board ID nor the code.
#[test]
fn locked_to_the_code() {
    let a = Account::fresh();
    let save = Save { at: 42, files: files(&[("challenge", "{\"rank\":3}"), ("career", "{}")]) };
    let blob = seal(&a, &save);
    assert_eq!(open(&a, &blob), Some(save.clone()));
    let again = Account::from_code(&a.code()).unwrap();
    assert_eq!(open(&again, &blob), Some(save.clone()), "a second install with the same code opens it");
    assert_eq!(open(&Account::fresh(), &blob), None, "another account's key doesn't");
    let text = String::from_utf8_lossy(&blob);
    assert!(!text.contains("rank") && !text.contains("challenge"), "the server sees no contents");
    let mut bad = blob.clone();
    *bad.last_mut().unwrap() ^= 1;
    assert_eq!(open(&a, &bad), None, "a damaged blob is refused");
    assert_ne!(seal(&a, &save), blob, "each send has its own nonce");
    let id = box_id(&a);
    assert_eq!((id.len(), id.bytes().all(|b| b.is_ascii_hexdigit())), (64, true));
    assert_eq!(id, box_id(&again));
    assert!(!id.contains(&a.id()) && !a.id().contains(&id[..8]));
}

/// The newest wins; an install that never synced counts as older than any cloud copy.
#[test]
fn newest_wins() {
    let mine = files(&[("challenge", "a")]);
    let h = digest(&mine);
    let cloud = |at, f: &Files| Save { at, files: f.clone() };
    let theirs = files(&[("challenge", "b")]);
    assert_eq!(pick(&h, 10, false, None), Pick::Send);
    assert_eq!(pick(&digest(&Files::new()), 0, true, None), Pick::Keep, "nothing anywhere: nothing to send");
    assert_eq!(pick(&h, 10, false, Some(&cloud(5, &mine))), Pick::Keep);
    assert_eq!(pick(&h, 10, false, Some(&cloud(20, &theirs))), Pick::Take);
    assert_eq!(pick(&h, 30, false, Some(&cloud(20, &theirs))), Pick::Send);
    assert_eq!(pick(&h, 0, false, Some(&cloud(1, &theirs))), Pick::Take);
}

/// The server's part (`tools/cloud-save/worker.js`) on a local port: GET and PUT of one blob per box.
fn server() -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut boxes: HashMap<String, Vec<u8>> = HashMap::new();
        for c in l.incoming() {
            let Ok(mut c) = c else { continue };
            let mut buf = Vec::new();
            let mut b = [0u8; 4096];
            let head_end = loop {
                let n = c.read(&mut b).unwrap_or(0);
                if n == 0 {
                    break None;
                }
                buf.extend_from_slice(&b[..n]);
                if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break Some(i + 4);
                }
            };
            let Some(head_end) = head_end else { continue };
            let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
            let len = head
                .lines()
                .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0)))
                .unwrap_or(0);
            while buf.len() < head_end + len {
                let n = c.read(&mut b).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&b[..n]);
            }
            let mut first = head.split_whitespace();
            let (method, path) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
            let (status, body) = match (method, boxes.get(path)) {
                ("GET", Some(blob)) => ("200 OK", blob.clone()),
                ("GET", None) => ("404 Not Found", Vec::new()),
                ("PUT", _) => {
                    boxes.insert(path.to_string(), buf[head_end..head_end + len].to_vec());
                    ("204 No Content", Vec::new())
                }
                _ => ("405 Method Not Allowed", Vec::new()),
            };
            let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = c.write_all(&body);
        }
    });
    url
}

/// Ticks `cloud` (with the files `disk` holds; a copy it returns is written there) until `done`, for up to 8 s.
fn run(cloud: &Cloud, a: &Account, disk: &mut Files, done: impl Fn(&Cloud, &Files) -> bool) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(8);
    // a tick first: the files may have changed since the last look
    loop {
        if std::time::Instant::now() > end {
            let s = cloud.inner();
            panic!("the sync didn't finish: fetched {} busy {} wait {} cloud {:?} stamp {:?} disk {disk:?}", s.fetched, s.busy, s.wait, s.cloud, s.stamp);
        }
        if let Some(f) = cloud.tick(a, || disk.clone()) {
            *disk = f;
        }
        if done(cloud, disk) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Progress made on one install appears on a second install that entered the same code, and the newer of two
/// installs' progress is the one both end up with.
#[test]
fn second_install_gets_the_progress() {
    let url = server();
    two_installs(&url, true);
}

fn two_installs(url: &str, check_backup: bool) {
    let a = Account::fresh();
    let (d1, d2) = (scratch("one"), scratch("two"));
    let one = Cloud::eager(url, &d1);
    let mut disk1 = files(&[("challenge", "{\"rank\":2}"), ("career", "{\"Ann\":{\"won\":4}}")]);
    run(&one, &a, &mut disk1, |c, _| c.in_step());

    // the second install had progress of its own, from before it entered the code: the account's replaces it, kept
    // in a backup
    let two = Cloud::eager(url, &d2);
    let b = Account::from_code(&a.code()).unwrap();
    let mut disk2 = files(&[("challenge", "{\"rank\":0}")]);
    run(&two, &b, &mut disk2, |c, d| c.in_step() && d.contains_key("career"));
    assert_eq!(disk2, disk1, "the first install's progress arrived");
    if check_backup {
        let kept = std::fs::read_to_string(d2.join("cloud-backup.json")).unwrap();
        assert!(kept.contains("rank\\\":0"), "{kept}");
    }

    // the second install plays on and saves: the first gets it at its next launch
    std::thread::sleep(std::time::Duration::from_millis(5));
    disk2.insert("challenge".into(), "{\"rank\":3}".into());
    run(&two, &b, &mut disk2, |c, _| c.in_step());
    let relaunched = Cloud::eager(url, &d1);
    run(&relaunched, &a, &mut disk1, |c, d| c.in_step() && d.get("challenge").is_some_and(|t| t.contains('3')));
    assert_eq!(disk1, disk2);

    // an older install that changed nothing since its last sync sends nothing back over the newer copy
    let stale = Cloud::eager(url, &d2);
    let mut old = disk2.clone();
    run(&stale, &b, &mut old, |c, _| c.in_step());
    assert_eq!(old, disk2);
}

/// The same against the deployed server (`tools/cloud-save/`, `URL`): `cargo test -p hst-base cloud_live -- --ignored`.
#[test]
#[ignore = "talks to the deployed cloud save server"]
fn cloud_live_second_install() {
    two_installs(URL, true);
}
