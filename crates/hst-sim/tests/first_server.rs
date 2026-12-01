//! The first server as a match setting (`Score::first_server`): the chosen player serves the first game from the
//! deuce court and the rotation goes on from them; player 0 is the original's fresh match.

use hst_sim::flow::serve_placement;
use hst_sim::score::{AD_COURT, DEUCE_COURT, Event, Rules, Score};

const SINGLES: Rules = Rules { sets: 2, games: 4, no_deuce: false, one_point_games: false, players: 2 };
const DOUBLES: Rules = Rules { players: 4, ..SINGLES };

/// `team` wins `n` points, the score moving on as the match does after each.
fn win(s: &mut Score, r: &Rules, team: usize, n: usize) {
    for _ in 0..n {
        if s.point(r, team) == Some(Event::Game) {
            s.new_game();
        }
        s.note_tiebreak_start();
        s.change_ends();
        s.next_point(r);
    }
}

/// (server, receiver, side) now.
fn turn(s: &Score) -> (i32, i32, i32) {
    (s.server, s.receiver, s.side)
}

#[test]
fn offbeat_first_server_default_is_the_original() {
    assert_eq!(Score::first_server(0, 2), Score::new());
    assert_eq!(Score::first_server(0, 4), Score::new());
}

#[test]
fn offbeat_first_server_singles_2p() {
    let mut s = Score::first_server(1, 2);
    assert_eq!(turn(&s), (1, 0, DEUCE_COURT));
    // the server stands at the baseline on their own end, the receiver across the net
    let (p0, p1) = (serve_placement(0, &s, 0, 3.0, 0, false), serve_placement(1, &s, 0, 3.0, 0, false));
    let p = serve_placement(0, &Score::new(), 0, 3.0, 0, false).pos;
    assert_eq!(p1.pos, [-p[0], 0.0, -p[2]], "2P serves from 1P's opening spot, mirrored to their end");
    assert!(p0.pos[2].signum() != p1.pos[2].signum(), "server and receiver on opposite ends");
    win(&mut s, &SINGLES, 0, 1);
    assert_eq!(turn(&s), (1, 0, AD_COURT));
    win(&mut s, &SINGLES, 0, 3);
    assert_eq!(turn(&s), (0, 1, DEUCE_COURT), "player 0 serves the second game");
    win(&mut s, &SINGLES, 1, 4);
    assert_eq!(turn(&s), (1, 0, DEUCE_COURT), "and 2P the third");
}

#[test]
fn offbeat_first_server_doubles_any_of_four() {
    // the order goes on from the chosen player: 0, 1, 2, 3, 0, …
    for first in 0..4 {
        let mut s = Score::first_server(first, 4);
        for game in 0..6 {
            let server = (first + game) % 4;
            let deuce_receiver = if server & 1 == 0 { 1 } else { 0 };
            assert_eq!(turn(&s), (server, deuce_receiver, DEUCE_COURT), "first {first}, game {game}");
            let team = game as usize & 1;
            win(&mut s, &DOUBLES, team, 1);
            assert_eq!(turn(&s), (server, deuce_receiver ^ 2, AD_COURT), "first {first}, game {game}: the partner receives");
            // games split, so the set goes on
            win(&mut s, &DOUBLES, team, 3);
        }
    }
}

#[test]
fn offbeat_first_server_3p_serves_for_the_first_team() {
    let s = Score::first_server(2, 4);
    assert_eq!(turn(&s), (2, 1, DEUCE_COURT));
    // 3P (player 2) stands where player 0 would serve from, player 0 takes the partner's place at the net
    let serve = |p, s: &Score| serve_placement(p, s, 0, 3.0, 0, false).pos;
    assert_eq!(serve(2, &s), serve(0, &Score::new()));
    assert_eq!(serve(0, &s), serve(2, &Score::new()));
}

#[test]
fn offbeat_first_server_next_set_after_a_tiebreak() {
    // the set after a tiebreak opens one rotation after the tiebreak's first server, counted from the chosen one
    let mut s = Score::first_server(3, 4);
    for _ in 0..4 {
        win(&mut s, &DOUBLES, 0, 4);
        win(&mut s, &DOUBLES, 1, 4);
    }
    assert!(s.tiebreak);
    let tb_server = s.server;
    assert_eq!(tb_server, (3 + 8) % 4);
    win(&mut s, &DOUBLES, 0, 7);
    assert_eq!(s.sets, [1, 0]);
    assert_eq!(s.server, (tb_server + 1) % 4);
    assert_eq!(s.side, DEUCE_COURT);
}

#[test]
fn offbeat_first_server_not_on_court_is_1p() {
    assert_eq!(Score::first_server(2, 2), Score::new(), "no 3P in singles");
    assert_eq!(Score::first_server(3, 2), Score::new(), "no 4P in singles");
    assert_eq!(Score::first_server(-1, 4), Score::new());
}
