//! F29: mod characters as opponents, a choice on the Setup page: with Mod opponents on, the ladder takes this machine's
//! mod characters too, each at the rungs its AI skill fits (F30's `ladder_with`), so the run still gets harder each
//! win; off, a run meets disc characters only. The run keeps the choice (in its rules) to the end, a resumed one too.

use super::*;

impl Menu {
    /// The mod characters the ladder takes: the run's choice once it's on (no run: the Setup page's), none when off.
    pub(super) fn gauntlet_mod_foes(&self) -> Vec<ModFoe> {
        let on = self.gauntlet.run.as_ref().map_or(self.gauntlet.rules.mods, |r| r.rules.mods);
        if on { self.gauntlet_mods() } else { Vec::new() }
    }

    /// The Setup strip's Mod opponents cell, there only when this machine has a mod character the ladder could take.
    pub(super) fn gauntlet_mods_cell(&self) -> Option<(SetupRow, &'static str)> {
        (!self.gauntlet_mods().is_empty()).then_some((SetupRow::Mods, "Mod opponents"))
    }
}
