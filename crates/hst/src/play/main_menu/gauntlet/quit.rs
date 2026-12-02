//! B832a: Quit on the Ladder asks first, as the tournament's Standings do: Save and Quit keeps the run for Continue,
//! Quit without Saving ends it and deletes its save, Cancel (or Back) stays on the Ladder.

use super::*;
use super::super::tour::{QUIT_CHOICES, QuitChoice};

impl Menu {
    /// Quit on the Ladder: the Quit the run? pop-up, on its first choice.
    pub(super) fn gauntlet_quit_open(&mut self, out: &mut Vec<Effect>) {
        self.gauntlet.quit = Some(0);
        out.push(Effect::Sound(2));
    }

    /// The pop-up's presses: move between its choices, choose one, or Back for Cancel.
    pub(super) fn gauntlet_quit_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let Some(q) = self.gauntlet.quit else { return };
        let n = QUIT_CHOICES.len();
        if k.up || k.down || k.left || k.right {
            self.gauntlet.quit = Some(if k.down || k.right { (q + 1) % n } else { (q + n - 1) % n });
            out.push(Effect::Sound(0));
            return;
        }
        let choice = if k.back {
            QuitChoice::Cancel
        } else if k.ok {
            QUIT_CHOICES[q.min(n - 1)]
        } else {
            return;
        };
        self.gauntlet.quit = None;
        match choice {
            QuitChoice::Cancel => out.push(Effect::Sound(1)),
            // the run is saved after every match: home, Gauntlet goes on from its Ladder
            QuitChoice::Save => self.gauntlet_home(out, 2),
            QuitChoice::Drop => {
                // no run: the save writes this format's run as gone (the best stays as it was)
                self.gauntlet.run = None;
                out.push(Effect::GauntletSave);
                self.gauntlet_home(out, 2);
            }
        }
    }

    /// The legend while the pop-up is up.
    pub(super) fn gauntlet_quit_legend(&self) -> Option<Vec<(super::super::legend::Act, &'static str)>> {
        use super::super::legend::Act as L;
        self.gauntlet.quit.map(|_| vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Cancel")])
    }

    /// The pointer's cursor while the pop-up is up (`pointer::choose`).
    pub(in crate::play::main_menu) fn gauntlet_quit_cursor(&mut self) -> Option<&mut usize> {
        self.gauntlet.quit.as_mut()
    }
}

/// The pop-up drawn over the Ladder, as the tournament's.
pub(super) fn draw(d: &mut Draw, m: &Menu, hand_x: f32) {
    if let Some(q) = m.gauntlet.quit {
        super::super::tour_screen::quit_popup(d, q, hand_x, "Quit the run?", ["Keep this run to continue later", "End this run and delete its save", "Back to the ladder"]);
    }
}
