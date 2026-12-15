//! B671a (ours, the user's board D) gave the pause screen a tab of the Offbeat rules on; F125 (concept K29, layout 1)
//! turns it into the match conditions: the court banner over the dialog (the court's name in gold, its surface in
//! cyan with its speed and bounce meters), the "Match conditions" chips under it (shot markers off, each player's
//! handicap, who serves first when it isn't 1P, each Offbeat rule; "Standard rules" with none of those) and the top
//! bar's match length in the banner's lettering ("1 Set" gold, "4 Games" cyan). Drawing only (`conditions_art`):
//! nothing here touches the match.

use bevy::prelude::*;

use super::super::conditions_art;
use super::super::first_server::FirstServer;
use super::super::handicap::Handicaps;
use super::super::main_menu::court_picker;
use super::{Game, Pads};

/// The chips' and the banner's widest (disc px): the dialog's width.
const MAX_W: f32 = super::BOX_W;
/// The top bar's match length's height (disc px), as the original's digits.
pub(super) const LENGTH_H: f32 = 22.0;

/// The match's court as the banner says it: its name (a court mod's own) and its `--court` (1–11).
#[derive(Resource, Default, Clone)]
pub(super) struct Venue {
    pub(super) name: String,
    pub(super) court: usize,
}

/// What the pictures were last made from.
#[derive(PartialEq)]
struct Made {
    chips: Vec<(String, bool)>,
    length: (i32, i32),
}

/// The pictures and their sizes (disc px): the chips (`tab`), the court banner, the top bar's match length.
#[derive(Resource, Default)]
pub(super) struct RulesTab {
    made: Option<Made>,
    pub(super) tab: Option<(Handle<Image>, [f32; 2])>,
    pub(super) banner: Option<(Handle<Image>, [f32; 2])>,
    pub(super) length: Option<(Handle<Image>, [f32; 2])>,
}

impl RulesTab {
    pub(super) fn size(&self) -> Option<[f32; 2]> {
        self.tab.as_ref().map(|t| t.1)
    }

    pub(super) fn banner_size(&self) -> Option<[f32; 2]> {
        self.banner.as_ref().map(|t| t.1)
    }

    pub(super) fn length_size(&self) -> Option<[f32; 2]> {
        self.length.as_ref().map(|t| t.1)
    }
}

/// The chips for the match's settings, in order: shot markers off, each handicapped player's ("1P: 2 grades down",
/// the player by their seat's label), who serves first when not 1P, then each Offbeat rule ("Offbeat: Turbo", the
/// only orange ones); "Standard rules" alone when there are none.
pub(super) fn chips(markers_off: bool, handicaps: &[(&str, String)], first: Option<&str>, offbeat: &[&str]) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    if markers_off {
        out.push(("Shot markers off".to_string(), false));
    }
    out.extend(handicaps.iter().map(|(who, h)| (format!("{who}: {h}"), false)));
    out.extend(first.map(|who| (format!("{who} serves first"), false)));
    out.extend(offbeat.iter().map(|r| (format!("Offbeat: {r}"), true)));
    if out.is_empty() {
        out.push((conditions_art::STANDARD.to_string(), false));
    }
    out
}

/// Makes the pictures when the pause opens on a match whose settings they don't show yet (the banner once a match).
#[allow(clippy::too_many_arguments)]
pub(super) fn refresh(
    menu: Res<super::Menu>,
    g: Res<Game>,
    pads: Res<Pads>,
    venue: Option<Res<Venue>>,
    handicaps: Option<Res<Handicaps>>,
    first: Option<Res<FirstServer>>,
    mut tab: ResMut<RulesTab>,
    mut images: ResMut<Assets<Image>>,
) {
    if !menu.open {
        return;
    }
    let n = g.players.len();
    let seat = |i: usize| super::super::name_tags::slot_label(pads.slot_of(i, n).unwrap_or(4));
    let hc: Vec<(&str, String)> = handicaps.map_or_else(Vec::new, |h| (0..n.min(4)).filter(|&i| !h.0[i].is_none()).map(|i| (seat(i), court_picker::handicap_words(&h.0[i]))).collect());
    let first = first.map(|f| f.0 as usize).filter(|&f| f > 0 && f < n).map(seat);
    let markers_off = super::super::NO_MARKS.load(std::sync::atomic::Ordering::Relaxed);
    let want = Made {
        chips: chips(markers_off, &hc, first, &super::super::main_menu::offbeat::chips(&g.offbeat)),
        length: (g.rules.sets.clamp(1, 3) * 2 - 1, g.rules.games.clamp(1, 6)),
    };
    if tab.banner.is_none()
        && let Some(v) = venue.as_deref().filter(|v| !v.name.is_empty())
    {
        let (img, size) = conditions_art::court_banner(&v.name, court_picker::surface(v.court), MAX_W);
        tab.banner = Some((images.add(img), size));
    }
    if tab.made.as_ref() == Some(&want) {
        return;
    }
    let (img, size) = conditions_art::condition_chips(&want.chips, MAX_W);
    tab.tab = Some((images.add(img), size));
    let (sets, games) = conditions_art::length_words(want.length.0, want.length.1);
    let (img, size) = conditions_art::match_length(&sets, &games, LENGTH_H);
    tab.length = Some((images.add(img), size));
    tab.made = Some(want);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// K29: every changed setting gets its chip in order, the Offbeat rules orange; nothing changed is one
    /// "Standard rules" chip.
    #[test]
    fn chips_say_every_changed_setting() {
        let c = chips(true, &[("1P", "2 grades down".into())], Some("2P"), &["Bounce", "Turbo"]);
        let words: Vec<&str> = c.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(words, ["Shot markers off", "1P: 2 grades down", "2P serves first", "Offbeat: Bounce", "Offbeat: Turbo"]);
        assert_eq!(c.iter().map(|c| c.1).collect::<Vec<_>>(), [false, false, false, true, true]);
        assert_eq!(chips(false, &[], None, &[]), [("Standard rules".to_string(), false)]);
    }
}
