//! B1074: a start system's work handed to the async pool ([`await_job`]) holds the start's next systems, not the
//! frames.
use super::*;

#[test]
fn a_start_waits_for_an_awaited_job() {
    #[derive(Resource, Default)]
    struct Ran(Vec<u32>);
    static GATE: AtomicBool = AtomicBool::new(false);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, plugin)).init_resource::<Ran>();
    app.world_mut().resource_mut::<Next>().0 = Some(Mode::new(|app| {
        let hand_off = |mut c: Commands, mut r: ResMut<Ran>| {
            let job = crate::jobs::spawn(|| {
                while !GATE.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            });
            await_job(&mut c, job.expect("an async pool"));
            r.0.push(1);
        };
        app.add_systems(Startup, (hand_off, |mut r: ResMut<Ran>| r.0.push(2)).chain());
    }));
    while app.world().resource::<Next>().0.is_some() {
        app.update();
    }
    for _ in 0..5 {
        app.update();
    }
    assert!(app.world().contains_resource::<Starting>(), "the start went on without the job");
    assert_eq!(app.world().resource::<Ran>().0, [1]);
    GATE.store(true, Ordering::Relaxed);
    for _ in 0..200 {
        if !app.world().contains_resource::<Starting>() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
        app.update();
    }
    assert!(!app.world().contains_resource::<Starting>(), "the start never finished");
    assert_eq!(app.world().resource::<Ran>().0, [1, 2]);
}
