//! The pad bot's virtual pad: the one way a pad bot acts on the match. It holds the same state a person's pad
//! does (left stick bytes, held buttons) and hands the match one wire pad per tick (`replay::Pad`), which goes the
//! same way a local pad's does, so the bot can do nothing a person couldn't.
//!
//! A press is a button down this tick that was up the tick before, as the match reads presses: a button pressed on
//! two ticks in a row is held, not pressed twice, so `press` refuses a button that was down last tick (the bot has
//! to let go for a tick first, as a thumb does).

use crate::replay::Pad;

/// ✕: topspin; tosses and hits a serve.
pub const CROSS: u16 = Pad::CROSS;
/// ○: slice; tosses and hits a serve.
pub const CIRCLE: u16 = Pad::CIRCLE;
/// △: lob; underhand serve.
pub const TRIANGLE: u16 = Pad::TRIANGLE;
/// □: hurries the post-point (never serves).
pub const SQUARE: u16 = Pad::SQUARE;

/// The left stick's centre byte.
const CENTRE: u8 = 0x80;

/// A stick axis −1..1 as its byte: 0x00 full left/up, 0x80 centre, 0xff full right/down.
pub fn stick_byte(v: f32) -> u8 {
    (128.0 + v.clamp(-1.0, 1.0) * if v < 0.0 { 128.0 } else { 127.0 }).round() as u8
}

/// The pad the bot holds: what it sets this tick, and what went out last tick (for the presses).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VirtualPad {
    now: Pad,
    last: Pad,
}

impl Default for VirtualPad {
    fn default() -> Self {
        let idle = Pad { buttons: 0, rx: CENTRE, ry: CENTRE, lx: CENTRE, ly: CENTRE };
        VirtualPad { now: idle, last: idle }
    }
}

impl VirtualPad {
    /// Push the left stick toward court direction `dir` (game x, z; its length 0..1 is how far), as seen through
    /// the screen: `flipped` when the camera looks from the +z end, where stick up runs toward −z.
    pub fn run(&mut self, dir: [f32; 2], flipped: bool) {
        let [x, z] = if flipped { [-dir[0], -dir[1]] } else { dir };
        let len = (x * x + z * z).sqrt();
        let [x, z] = if len > 1.0 { [x / len, z / len] } else { [x, z] };
        // stick up (court +z unflipped) is a low byte
        (self.now.lx, self.now.ly) = (stick_byte(x), stick_byte(-z));
    }

    /// Let the left stick go back to the centre.
    pub fn centre(&mut self) {
        (self.now.lx, self.now.ly) = (CENTRE, CENTRE);
    }

    /// Press `button` this tick. False (nothing pressed) when it was down last tick: it has to come up first.
    pub fn press(&mut self, button: u16) -> bool {
        if self.last.buttons & button != 0 {
            return false;
        }
        self.now.buttons |= button;
        true
    }

    /// Whether `button` could be pressed this tick (it was up last tick).
    pub fn can_press(&self, button: u16) -> bool {
        self.last.buttons & button == 0
    }

    /// This tick's pad as it goes to the match; the buttons come up again for the next tick (a press lasts one
    /// tick), the stick stays where it was put.
    pub fn send(&mut self) -> Pad {
        let out = self.now;
        self.last = out;
        self.now.buttons = 0;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_needs_the_button_up_the_tick_before() {
        let mut p = VirtualPad::default();
        assert!(p.press(CROSS));
        assert_eq!(p.send().buttons, CROSS);
        // down last tick: refused, and nothing goes out
        assert!(!p.can_press(CROSS) && !p.press(CROSS));
        assert!(p.press(CIRCLE));
        assert_eq!(p.send().buttons, CIRCLE);
        assert!(p.press(CROSS));
        assert_eq!(p.send().buttons, CROSS);
    }

    #[test]
    fn the_stick_runs_through_the_screen() {
        let mut p = VirtualPad::default();
        p.run([0.0, 1.0], false);
        let s = p.send();
        assert_eq!((s.lx, s.ly), (0x80, 0x00));
        // seen from the +z end the same court direction is stick down
        p.run([0.0, 1.0], true);
        let s = p.send();
        assert_eq!((s.lx, s.ly), (0x80, 0xff));
        p.run([3.0, 0.0], false);
        assert_eq!(p.send().lx, 0xff);
        p.centre();
        let s = p.send();
        assert_eq!((s.lx, s.ly, s.buttons), (0x80, 0x80, 0));
    }
}
