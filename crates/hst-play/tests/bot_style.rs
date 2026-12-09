//! F112: the human-like computer player's playstyles in headless singles matches against the stock computer player.
//! At the opponent's contacts the bot sits near its home spot; baseliners and counterpunchers stay deep,
//! serve-and-volleyers reach the net after coming in; no style runs much more per ball than the stock computer
//! player does in its place. Needs the user's disc; skipped without. `STYLE=<word>` runs one style, `DUMP=1` prints
//! every contact.

use hst_play::play::bot_pad::{Tick, headless, headless_stock};
use hst_sim::bot::Moment;
use hst_sim::bot::dials::{HumanBot, Level};
use hst_sim::bot::style::{Phase, Style};
use hst_sim::lines::{BASELINE, SERVICE_LINE};

const TICKS: usize = 12000;
/// Both pairings: the bot as 2P on character 1, then on character 6.
const MATCHES: [([usize; 2], u64); 2] = [([6, 1], 1), ([1, 6], 2)];

/// The bot at one of the opponent's contacts.
#[derive(Clone, Copy, Debug)]
struct Contact {
    /// Its distance (m) from its home spot, and how far from the net it stood.
    off: f32,
    depth: f32,
    phase: Phase,
    /// It was in the same phase at the opponent's contact before, this point: it had a whole ball's time to get to
    /// this home spot (not just sent forward by its own approach shot).
    settled: bool,
}

/// What a match shows of the bot's positioning.
#[derive(Debug, Default)]
struct Sums {
    contacts: Vec<Contact>,
    /// Metres run during points, points played, and the opponent's shots in play.
    run: f32,
    points: u32,
    shots: u32,
}

fn sums(ticks: &[Tick]) -> Sums {
    let mut s = Sums::default();
    let mut last: Option<Phase> = None;
    for w in ticks.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if b.moment == Moment::Between {
            last = None;
        } else if a.moment != Moment::Between {
            s.run += ((b.me[0] - a.me[0]).powi(2) + (b.me[2] - a.me[2]).powi(2)).sqrt();
        }
        if b.points != a.points || b.games != a.games {
            s.points += 1;
        }
        // the opponent (player 0) just struck the ball
        if b.hitter != 0 || a.hitter == 0 || b.moment != Moment::Rally {
            continue;
        }
        s.shots += 1;
        let Some((home, phase)) = a.stance else { continue };
        let off = ((a.me[0] - home[0]).powi(2) + (a.me[2] - home[1]).powi(2)).sqrt();
        s.contacts.push(Contact { off, depth: a.me[2].abs(), phase, settled: last == Some(phase) });
        last = Some(phase);
        if std::env::var("DUMP").is_ok() {
            eprintln!("    {phase:?} me {:.2},{:.2} home {:.2},{:.2} them {:.2},{:.2}", a.me[0], a.me[2], home[0], home[1], a.them[0], a.them[2]);
        }
    }
    s
}

fn median(v: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = v.collect();
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

#[test]
fn bot_styles_hold_their_home_spots() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let iso = hst_data::fixture::ISO_PATH;
    let only = std::env::var("STYLE").ok();
    let styles: Vec<Style> = Style::ALL.into_iter().filter(|s| only.as_deref().is_none_or(|w| w == s.word())).collect();
    // every match at once, each on its own thread (each is its own app)
    let (stock, runs): (Vec<Sums>, Vec<Vec<Sums>>) = std::thread::scope(|sc| {
        let stock: Vec<_> = MATCHES.iter().map(|&(c, _)| sc.spawn(move || sums(&headless_stock(iso, c, TICKS)))).collect();
        let runs: Vec<Vec<_>> = styles
            .iter()
            .map(|&style| MATCHES.iter().map(|&(c, seed)| sc.spawn(move || sums(&headless(iso, c, HumanBot::at(Level::Pro, seed).with_style(style), TICKS)))).collect())
            .collect();
        (stock.into_iter().map(|h| h.join().unwrap()).collect(), runs.into_iter().map(|r| r.into_iter().map(|h| h.join().unwrap()).collect()).collect())
    });
    let stock = stock.iter().fold((0.0, 0, 0), |(r, p, n), s| (r + s.run, p + s.points, n + s.shots));
    let (stock_point, stock_shot) = (stock.0 / stock.1.max(1) as f32, stock.0 / stock.2.max(1) as f32);
    eprintln!("stock: {:.0} m, {} points, {} shots faced: {stock_point:.2} m a point, {stock_shot:.2} m a shot", stock.0, stock.1, stock.2);
    for (style, all) in styles.into_iter().zip(runs) {
        let c: Vec<Contact> = all.iter().flat_map(|s| s.contacts.iter().copied()).collect();
        let (run, points, shots) = all.iter().fold((0.0, 0, 0), |(r, p, n), s| (r + s.run, p + s.points, n + s.shots));
        let (per_point, per_shot) = (run / points.max(1) as f32, run / shots.max(1) as f32);
        eprintln!("{style:?}: {run:.0} m, {points} points, {shots} shots faced: {per_point:.2} m a point ({:.2}x stock), {per_shot:.2} m a shot ({:.2}x stock)", per_point / stock_point, per_shot / stock_shot);
        for ph in [Phase::Serving, Phase::Returning, Phase::Rally, Phase::AtNet] {
            let of = |settled: bool| c.iter().filter(move |k| k.phase == ph && (!settled || k.settled));
            eprintln!(
                "  {ph:?}: {} contacts, median {:.2} m off home, {:.2} m from the net; settled {}: {:.2} m off, {:.2} m from the net",
                of(false).count(),
                median(of(false).map(|k| k.off)),
                median(of(false).map(|k| k.depth)),
                of(true).count(),
                median(of(true).map(|k| k.off)),
                median(of(true).map(|k| k.depth)),
            );
        }
        // the opponent's serves aside (the receiver can't move while the server tosses), and the contacts right after
        // its own approach shot sent its home spot forward
        let off = median(c.iter().filter(|k| k.settled && k.phase != Phase::Returning).map(|k| k.off));
        let at_net = c.iter().filter(|k| k.phase == Phase::AtNet).count();
        assert!(c.len() > 40, "{style:?}: too few contacts");
        assert!(off < 1.5, "{style:?}: median {off:.2} m off its home spot");
        // per shot it faced, not per point: its rallies run longer than the stock player's, so a point holds more balls
        assert!(per_shot < 1.3 * stock_shot, "{style:?}: {per_shot:.2} m a shot, stock {stock_shot:.2}");
        match style {
            Style::Baseliner | Style::Counterpuncher => {
                let deep = median(c.iter().filter(|k| k.phase != Phase::AtNet).map(|k| k.depth));
                assert!(deep > BASELINE - 0.3, "{style:?}: median {deep:.2} m from the net");
                assert!(at_net * 10 <= c.len(), "{style:?}: at the net {at_net} of {}", c.len());
            }
            Style::NetRusher => {
                let net = median(c.iter().filter(|k| k.phase == Phase::AtNet && k.settled).map(|k| k.depth));
                assert!(at_net * 4 >= c.len(), "{style:?}: at the net only {at_net} of {}", c.len());
                assert!(net < SERVICE_LINE, "{style:?}: settled at the net, median {net:.2} m from it");
            }
            Style::AllCourt => {}
        }
    }
}

#[test]
fn bot_style_rides_the_human_cpu_flag() {
    use hst_play::play::bot_pad::{human_cpu_flag, human_cpu_styles, human_cpus, with_styles};
    let seats = vec![(1, Level::Pro, Some(42)), (2, Level::Club, None)];
    let flag = with_styles(&human_cpu_flag(&seats), &[(1, Style::NetRusher), (2, Style::Counterpuncher)]);
    assert_eq!(flag, "2:pro:42:net,3:club:counter");
    assert_eq!(human_cpus(&flag), seats);
    assert_eq!(human_cpu_styles(&flag), [(1, Style::NetRusher), (2, Style::Counterpuncher)]);
    assert_eq!(human_cpu_styles("2:ace:base,3:pro"), [(1, Style::Baseliner)]);
}
