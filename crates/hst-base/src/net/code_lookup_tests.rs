//! B917: a short code's lookup takes the first fresh answer instead of waiting for the whole query.

use super::*;

fn now() -> i64 {
    unix_micros()
}

fn old() -> i64 {
    now() - (STALE as i64 + 60) * 1_000_000
}

/// A fresh answer ends the lookup at once, while the query still has nodes to hear from (the stream never ends).
#[test]
fn first_fresh_answer_wins_without_waiting_for_the_query() {
    let rt = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    let answers = n0_future::stream::iter(vec![("stale".to_string(), old()), ("live".to_string(), now())]).chain(n0_future::stream::pending());
    let got = rt.block_on(async { tokio::time::timeout(Duration::from_secs(1), first_fresh(answers)).await });
    assert_eq!(got.expect("waited for the whole query").map(|(t, _)| t), Some("live".into()));
}

/// With no fresh answer, the newest one once the query is over (so the miss can say how long ago its lobby closed).
#[test]
fn no_fresh_answer_gives_the_newest() {
    let rt = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    let older = old() - 5_000_000;
    let answers = n0_future::stream::iter(vec![("a".to_string(), older), ("b".to_string(), old()), ("c".to_string(), older)]);
    assert_eq!(rt.block_on(first_fresh(answers)).map(|(t, _)| t), Some("b".into()));
    assert_eq!(rt.block_on(first_fresh(n0_future::stream::iter(Vec::<(String, i64)>::new()))), None);
}
