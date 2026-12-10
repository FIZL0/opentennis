//! B764: the end screen's player plates. F101 (concept K22, option B "Name ribbon"): each card names its player on
//! a darker ribbon along its foot, the face up top: the player's own name, else their character's (a mod by its own
//! name), in the plate tag's lettering (white words, a dark outline), one size for every player and wrapped onto two
//! lines before it shrinks ([`name_tags::fit`]). The stats header keeps the seat's tag ("1P".."4P", a CPU's "COM",
//! its rank under it) beside the face. Drawing only: nothing here touches the match.

use bevy::prelude::*;

use super::super::name_tags::{self, Names};
use super::super::{Game, Pads};
use crate::Args;

/// F101: the stats header's ribbon: its top below the header's, its height, and the tallest a name line gets in it.
pub(super) const HEAD_RIBBON: [f32; 2] = [40.0, 26.0];
/// F134b: as tall as the ribbon's room (was 16), so a name reads.
const HEAD_LINE: f32 = 20.0;

/// The disc's characters by the select's order, as the character select names them.
const CHARACTERS: [&str; 14] =
    ["Ashley", "Cody", "Jun", "Kaito", "Momoko", "JJ", "Carol", "Big Chief", "Miranda", "Kent", "Lola", "Will", "Gloria", "Suzuki"];

/// A name's lines as set ([`name_tags::fit`]): their picture's size (disc px), the words' top in it and the lines'
/// height together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Set {
    pub(super) size: [f32; 2],
    pub(super) top: f32,
    pub(super) words: f32,
}

impl Set {
    /// Where the picture goes in `rect` (640×448): centred, the lines' middle on the rect's.
    pub(super) fn centred(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        [x + (w - self.size[0]) / 2.0, y + (h - self.words) / 2.0 - self.top, self.size[0], self.size[1]]
    }
}

/// Player `p`'s plate words' sizes: the slot tag (the stats header's, beside the face), the header's ribbon and the
/// score board's ribbon.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Sizes {
    pub(super) tag: [f32; 2],
    pub(super) head: Set,
    pub(super) board: Set,
    /// F105b: the player played with a handicap (the plate says so under the tag, [`HANDICAP`]).
    pub(super) handicap: bool,
}

/// Each player's words as set (F101, concept K22 option B): the tag ("1P".."4P", a CPU's "COM") and the name on
/// the ribbons (a human's own name, else the character's: a mod by its own name), in the plate tag's lettering, one
/// size across the players.
#[derive(Resource, Default)]
pub(super) struct Words {
    made: Option<(Vec<[String; 2]>, usize)>,
    pub(super) name: [Option<Handle<Image>>; 4],
    pub(super) ribbon: [Option<Handle<Image>>; 4],
    pub(super) chara: [Option<Handle<Image>>; 4],
    sizes: [Option<Sizes>; 4],
    title: Option<Handle<Image>>,
    rating: Option<Handle<Image>>,
    handicap: Option<Handle<Image>>,
}

impl Sizes {
    /// Sizes as a short name's come out, for the layout tests.
    #[cfg(test)]
    pub(super) fn sample() -> Self {
        let set = Set { size: [50.0, 20.0], top: 1.0, words: 18.0 };
        Sizes { tag: [40.0, 19.0], head: set, board: set, handicap: false }
    }
}

impl Words {
    /// Player `p`'s sizes once set.
    pub(super) fn widths(&self, p: usize) -> Option<Sizes> {
        self.sizes.get(p).copied().flatten()
    }

    /// The picture of one of our words' quads (None for the sheets' own, or before it is set).
    pub(super) fn image(&self, tex: super::Tex) -> Option<Handle<Image>> {
        use super::Tex;
        match tex {
            Tex::Name(p) => self.name.get(p)?.clone(),
            Tex::Ribbon(p) => self.ribbon.get(p)?.clone(),
            Tex::Chara(p) => self.chara.get(p)?.clone(),
            Tex::Title => self.title.clone(),
            Tex::Rating => self.rating.clone(),
            Tex::Handicap => self.handicap.clone(),
            _ => None,
        }
    }
}

/// F101: the stats board's own words, in the plate tag's lettering: "Stats" over the header, and the last row's name
/// without the disc sheet's "/100 pts" (its unit stands in the value column).
pub(super) const TITLE: (&str, f32) = ("Stats", 30.0);
/// F105b: the mark under a handicapped player's tag.
pub(super) const HANDICAP: (&str, f32) = ("Handicap", 12.0);
pub(super) const RATING: (&str, f32) = ("Match Rating", 16.0);

/// `words` on one line `h` disc px tall.
fn one_line((words, h): (&str, f32)) -> name_tags::fit::Fit {
    name_tags::fit::Fit { lines: vec![words.to_string()], h, squeeze: 1.0 }
}

/// The size of [`TITLE`]'s or [`RATING`]'s picture.
pub(super) fn label_set(label: (&str, f32)) -> Set {
    static SETS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Set>>> = std::sync::OnceLock::new();
    let mut sets = SETS.get_or_init(Default::default).lock().unwrap();
    *sets.entry(label.0.to_string()).or_insert_with(|| {
        let (_, size, top) = name_tags::fit::image(&one_line(label), 0.5);
        Set { size, top, words: label.1 }
    })
}

/// Player `i`'s character in words: a mod by its name, a disc one by the select's.
pub(in crate::play) fn character(args: &Args, mods: Option<&crate::mods::MatchMod>, i: usize) -> String {
    match mods.and_then(|m| m.get(i)) {
        Some(m) => m.name.clone(),
        None => {
            let c = args.chars.get(i).copied().unwrap_or([6, 1, 2, 3][i.min(3)]);
            CHARACTERS.get(c).copied().unwrap_or("?").to_string()
        }
    }
}

/// The tag's words: a CPU's "COM", a human's seat ("1P".."4P").
fn tag(slot: usize) -> String {
    name_tags::slot_label(slot).to_string()
}

/// The ribbon's words: a human's own name, else the character's.
fn ribbon(slot: usize, name: Option<&str>, chara: String) -> String {
    match name {
        Some(n) if slot < 4 => n.to_string(),
        _ => chara,
    }
}

/// F101: a header ribbon's room for the name in a 96-px column (3 px in either end, under the 2-px rule); F134b:
/// singles' 192-px one.
pub(super) fn head_room(singles: bool) -> [f32; 2] {
    [if singles { 186.0 } else { 90.0 }, HEAD_RIBBON[1] - 6.0]
}

/// Sets the words again when they change, once the match has a result (F2: or while the pause board is up).
#[allow(clippy::too_many_arguments)]
pub(super) fn refresh(
    g: Res<Game>,
    pads: Res<Pads>,
    args: Res<Args>,
    names: Option<Res<Names>>,
    mods: Option<Res<crate::mods::MatchMod>>,
    mut words: ResMut<Words>,
    mut images: ResMut<Assets<Image>>,
    pause: Option<Res<super::pause_board::PauseBoard>>,
    handicaps: Option<Res<crate::play::handicap::Handicaps>>,
) {
    // F2: the pause screen's board shows them too
    if g.match_stats.result.is_none() && !pause.is_some_and(|p| p.open) {
        return;
    }
    if words.title.is_none() {
        words.title = Some(images.add(name_tags::fit::image(&one_line(TITLE), 0.5).0));
    }
    if words.rating.is_none() {
        words.rating = Some(images.add(name_tags::fit::image(&one_line(RATING), 0.5).0));
    }
    if words.handicap.is_none() {
        words.handicap = Some(images.add(name_tags::fit::image(&one_line(HANDICAP), 0.5).0));
    }
    let n = g.players.len().min(4);
    let want: Vec<[String; 2]> = (0..n)
        .map(|p| {
            let slot = pads.slot_of(p, n).unwrap_or(4);
            [tag(slot), ribbon(slot, names.as_deref().and_then(|s| s.get(p)), character(&args, mods.as_deref(), p))]
        })
        .collect();
    if words.made.as_ref().is_some_and(|(w, k)| *w == want && *k == n) {
        return;
    }
    let lines = |room: [f32; 2], cap: f32| name_tags::fit::fit_all(&want.iter().map(|w| (w[1].as_str(), room)).collect::<Vec<_>>(), cap);
    let (head, board) = (lines(head_room(n < 3), HEAD_LINE), lines(super::popups::board_ribbon_room(n, g.rules.sets), name_tags::RIBBON_LINE));
    let set = |images: &mut Assets<Image>, f: &name_tags::fit::Fit| {
        let (img, size, top) = name_tags::fit::image(f, 0.5);
        (images.add(img), Set { size, top, words: f.h * f.lines.len() as f32 })
    };
    for p in 0..n {
        let (img, [w, h]) = (name_tags::tag_image(&want[p][0], name_tags::Style::Plate, 1.0), name_tags::tag_size(&want[p][0], name_tags::Style::Plate).0);
        words.name[p] = Some(images.add(img));
        let (hi, hs) = set(&mut images, &head[p]);
        let (bi, bs) = set(&mut images, &board[p]);
        (words.ribbon[p], words.chara[p]) = (Some(hi), Some(bi));
        let handicap = handicaps.as_deref().is_some_and(|h| h.0.get(p).is_some_and(|h| !h.is_none()));
        words.sizes[p] = Some(Sizes { tag: [w, h], head: hs, board: bs, handicap });
    }
    words.made = Some((want, n));
}

#[cfg(test)]
    pub(super) fn sample() -> Self {
        let set = Set { size: [50.0, 20.0], top: 1.0, words: 18.0 };
        Sizes { tag: [40.0, 19.0], head: set, board: set, handicap: false }
    }
}

impl Words {
    /// Player `p`'s sizes once set.
    pub(super) fn widths(&self, p: usize) -> Option<Sizes> {
        self.sizes.get(p).copied().flatten()
    }

    /// The picture of one of our words' quads (None for the sheets' own, or before it is set).
    pub(super) fn image(&self, tex: super::Tex) -> Option<Handle<Image>> {
        use super::Tex;
        match tex {
            Tex::Name(p) => self.name.get(p)?.clone(),
            Tex::Ribbon(p) => self.ribbon.get(p)?.clone(),
            Tex::Chara(p) => self.chara.get(p)?.clone(),
            Tex::Title => self.title.clone(),
            Tex::Rating => self.rating.clone(),
            Tex::Handicap => self.handicap.clone(),
            _ => None,
        }
    }
}

/// F101: the stats board's own words, in the plate tag's lettering: "Stats" over the header, and the last row's name
/// without the disc sheet's "/100 pts" (its unit stands in the value column).
pub(super) const TITLE: (&str, f32) = ("Stats", 30.0);
/// F105b: the mark under a handicapped player's tag.
pub(super) const HANDICAP: (&str, f32) = ("Handicap", 12.0);
pub(super) const RATING: (&str, f32) = ("Match Rating", 16.0);

/// `words` on one line `h` disc px tall.
fn one_line((words, h): (&str, f32)) -> name_tags::fit::Fit {
    name_tags::fit::Fit { lines: vec![words.to_string()], h, squeeze: 1.0 }
}

/// The size of [`TITLE`]'s or [`RATING`]'s picture.
pub(super) fn label_set(label: (&str, f32)) -> Set {
    static SETS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Set>>> = std::sync::OnceLock::new();
    let mut sets = SETS.get_or_init(Default::default).lock().unwrap();
    *sets.entry(label.0.to_string()).or_insert_with(|| {
        let (_, size, top) = name_tags::fit::image(&one_line(label), 0.5);
        Set { size, top, words: label.1 }
    })
}

/// Player `i`'s character in words: a mod by its name, a disc one by the select's.
pub(in crate::play) fn character(args: &Args, mods: Option<&crate::mods::MatchMod>, i: usize) -> String {
    match mods.and_then(|m| m.get(i)) {
        Some(m) => m.name.clone(),
        None => {
            let c = args.chars.get(i).copied().unwrap_or([6, 1, 2, 3][i.min(3)]);
            CHARACTERS.get(c).copied().unwrap_or("?").to_string()
        }
    }
}

/// The tag's words: a CPU's "COM", a human's seat ("1P".."4P").
fn tag(slot: usize) -> String {
    name_tags::slot_label(slot).to_string()
}

/// The ribbon's words: a human's own name, else the character's.
fn ribbon(slot: usize, name: Option<&str>, chara: String) -> String {
    match name {
        Some(n) if slot < 4 => n.to_string(),
        _ => chara,
    }
}

/// F101: a header ribbon's room for the name in a 96-px column (3 px in either end, under the 2-px rule); F134b:
/// singles' 192-px one.
pub(super) fn head_room(singles: bool) -> [f32; 2] {
    [if singles { 186.0 } else { 90.0 }, HEAD_RIBBON[1] - 6.0]
}

/// Sets the words again when they change, once the match has a result (F2: or while the pause board is up).
#[allow(clippy::too_many_arguments)]
pub(super) fn refresh(
    g: Res<Game>,
    pads: Res<Pads>,
    args: Res<Args>,
    names: Option<Res<Names>>,
    mods: Option<Res<crate::mods::MatchMod>>,
    mut words: ResMut<Words>,
    mut images: ResMut<Assets<Image>>,
    pause: Option<Res<super::pause_board::PauseBoard>>,
    handicaps: Option<Res<crate::play::handicap::Handicaps>>,
) {
    // F2: the pause screen's board shows them too
    if g.match_stats.result.is_none() && !pause.is_some_and(|p| p.open) {
        return;
    }
    if words.title.is_none() {
        words.title = Some(images.add(name_tags::fit::image(&one_line(TITLE), 0.5).0));
    }
    if words.rating.is_none() {
        words.rating = Some(images.add(name_tags::fit::image(&one_line(RATING), 0.5).0));
    }
    if words.handicap.is_none() {
        words.handicap = Some(images.add(name_tags::fit::image(&one_line(HANDICAP), 0.5).0));
    }
    let n = g.players.len().min(4);
    let want: Vec<[String; 2]> = (0..n)
        .map(|p| {
            let slot = pads.slot_of(p, n).unwrap_or(4);
            [tag(slot), ribbon(slot, names.as_deref().and_then(|s| s.get(p)), character(&args, mods.as_deref(), p))]
        })
        .collect();
    if words.made.as_ref().is_some_and(|(w, k)| *w == want && *k == n) {
        return;
    }
    let lines = |room: [f32; 2], cap: f32| name_tags::fit::fit_all(&want.iter().map(|w| (w[1].as_str(), room)).collect::<Vec<_>>(), cap);
    let (head, board) = (lines(head_room(n < 3), HEAD_LINE), lines(super::popups::board_ribbon_room(n, g.rules.sets), name_tags::RIBBON_LINE));
    let set = |images: &mut Assets<Image>, f: &name_tags::fit::Fit| {
        let (img, size, top) = name_tags::fit::image(f, 0.5);
        (images.add(img), Set { size, top, words: f.h * f.lines.len() as f32 })
    };
    for p in 0..n {
        let (img, [w, h]) = (name_tags::tag_image(&want[p][0], name_tags::Style::Plate, 1.0), name_tags::tag_size(&want[p][0], name_tags::Style::Plate).0);
        words.name[p] = Some(images.add(img));
        let (hi, hs) = set(&mut images, &head[p]);
        let (bi, bs) = set(&mut images, &board[p]);
        (words.ribbon[p], words.chara[p]) = (Some(hi), Some(bi));
        let handicap = handicaps.as_deref().is_some_and(|h| h.0.get(p).is_some_and(|h| !h.is_none()));
        words.sizes[p] = Some(Sizes { tag: [w, h], head: hs, board: bs, handicap });
    }
    words.made = Some((want, n));
}

/// Where a plate's tag `size` goes: in `room` (x from, to) beside the face, against its inner end on the left team
/// (`left`), from its outer end on the right, its middle at `y`. Too wide, it shrinks about its middle, keeping its
/// aspect.
pub(super) fn place(left: bool, y: f32, room: [f32; 2], [w, h]: [f32; 2]) -> [f32; 4] {
    let k = ((room[1] - room[0]) / w).min(1.0);
    let (w, h) = (w * k, h * k);
    [if left { room[1] - w } else { room[0] }, y - h / 2.0, w, h]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tag is the seat's, the ribbon the player's own name (a CPU's always its character's).
    #[test]
    fn words() {
        assert_eq!((tag(4), tag(1)), ("COM".to_string(), "2P".to_string()));
        assert_eq!(ribbon(1, Some("Anna"), "Jun".into()), "Anna");
        assert_eq!(ribbon(4, Some("Anna"), "Jun".into()), "Jun");
        assert_eq!(ribbon(0, None, "Jun".into()), "Jun");
        let s = Set { size: [40.0, 30.0], top: 2.0, words: 24.0 };
        assert_eq!(s.centred([100.0, 100.0, 80.0, 40.0]), [120.0, 106.0, 40.0, 30.0]);
    }
}
