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
        // per shot it faced, not per point: its rallies run longer than the stock player's, so a point holds more balls.
        // F117: a serve-and-volleyer also turns and runs back for the lobs over it, which the stock player, rarely at the
        // net, never has to
        let most = if style == Style::NetRusher { 1.6 } else { 1.3 };
        assert!(per_shot < most * stock_shot, "{style:?}: {per_shot:.2} m a shot, stock {stock_shot:.2}");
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

/// Points won by the bot (2P) and by the stock player, counted off the score's changes.
fn points(ticks: &[Tick]) -> [u32; 2] {
    let mut won = [0; 2];
    for w in ticks.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for side in 0..2 {
            if b.points[side] > a.points[side] || b.games[side] > a.games[side] {
                won[1 - side] += 1;
            }
        }
    }
    won
}

/// The stock player's balls that fly over the bot's head (crossing where it stood as they were hit higher than 3 m)
/// while it is at the net, and how many of those it played back.
fn lobs_over(ticks: &[Tick]) -> (u32, u32) {
    let (mut over, mut played) = (0, 0);
    // where the bot stood as the stock player hit (it was at the net), and whether the ball went over its head there
    let mut flight: Option<(f32, bool)> = None;
    for w in ticks.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if b.moment != Moment::Rally || b.hitter != a.hitter || b.points != a.points || b.games != a.games {
            if let Some((_, true)) = flight {
                over += 1;
                played += u32::from(b.hitter == 1 && a.hitter == 0);
            }
            flight = (b.moment == Moment::Rally && b.hitter == 0 && b.me[2].abs() < SERVICE_LINE).then_some((b.me[2], false));
            continue;
        }
        if let Some((z, high)) = flight.as_mut()
            && (a.ball[2] - *z) * (b.ball[2] - *z) < 0.0
            && -b.ball[1] > 3.0
        {
            *high = true;
        }
    }
    (over, played)
}

/// F117: a serve-and-volleyer at the net turns and runs back for a lob over its head instead of standing still: in one
/// match against the stock player, it plays most of them back (before F117 it played none).
#[test]
fn bot_at_the_net_chases_lobs() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let t = headless(hst_data::fixture::ISO_PATH, [1, 6], HumanBot::at(Level::Ace, 1).with_style(Style::NetRusher), 6000);
    let (over, played) = lobs_over(&t);
    eprintln!("lobs over its head at the net: {over}, played back {played}");
    assert!(over >= 2, "only {over} lobs over it");
    assert!(played * 2 > over, "played back {played} of {over}");
}

/// F117: Ace in each style against the stock player over 12 seeded matches (6 each way round, characters 1 and 6):
/// serve-and-volley wins at least 40% of its points now it chases lobs (18–170 before), the others stay well ahead.
/// About a minute: `tools/check.sh -p hst-play --test bot_style -- --ignored` after changing how the bot plays.
#[test]
#[ignore]
fn bot_styles_win_points_against_the_stock_cpu() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let iso = hst_data::fixture::ISO_PATH;
    let won: Vec<(Style, [u32; 2])> = std::thread::scope(|sc| {
        let runs: Vec<_> = Style::ALL
            .into_iter()
            .map(|style| {
                let hs: Vec<_> = (1..=12u64)
                    .map(|seed| {
                        let chars = if seed % 2 == 1 { [1, 6] } else { [6, 1] };
                        sc.spawn(move || points(&headless(iso, chars, HumanBot::at(Level::Ace, seed).with_style(style), 12000)))
                    })
                    .collect();
                (style, hs)
            })
            .collect();
        runs.into_iter()
            .map(|(style, hs)| (style, hs.into_iter().map(|h| h.join().unwrap()).fold([0, 0], |[a, b], [x, y]| [a + x, b + y])))
            .collect()
    });
    for (style, [bot, stock]) in won {
        let share = bot as f32 / (bot + stock).max(1) as f32;
        eprintln!("{style:?}: Ace {bot} – stock {stock} ({:.0}%)", share * 100.0);
        let floor = if style == Style::NetRusher { 0.4 } else { 0.55 };
        assert!(share >= floor, "{style:?}: Ace {bot} – stock {stock}");
    }
}
