//! F70: the Daily page's two kinds of daily, Stock and Modded, swapped with △ as □ swaps Singles and Doubles.

use super::*;

impl Menu {
    /// △ on the page: the other kind of daily shown, its next tier highlighted, its board read.
    pub(super) fn daily_swap_kind(&mut self, out: &mut Vec<Effect>) {
        let d = &mut self.net.daily;
        d.modded = !d.modded;
        self.sel = d.first_row();
        out.push(Effect::Sound(0));
        self.daily_refresh();
    }

    /// The kind of daily the page shows, as it names it.
    pub(super) fn daily_kind_name(&self) -> &'static str {
        if self.net.daily.modded { "Modded" } else { "Stock" }
    }
}
