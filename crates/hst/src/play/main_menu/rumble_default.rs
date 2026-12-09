//! M212: Match Rumble turned On once for players whose settings.txt predates On being the default (M211).
//!
//! Settings saved before then wrote `match_rumble = off` only because Off was the default, not by choice. A file
//! without the [`MARK`] line is such a file: its Match Rumble loads On. Every save writes the mark, so a later Off is
//! the player's own and stays Off.

/// The settings.txt key that says the file was saved with Match Rumble defaulting to On.
const MARK: &str = "match_rumble_default";

/// The mark's settings.txt line, written with every save.
pub(super) fn line() -> String {
    format!("{MARK} = on\n")
}

/// Match Rumble as loaded from `text`: On when the file predates the mark, else what it says (`saved`).
pub(super) fn migrate(text: &str, saved: bool) -> bool {
    saved || !text.lines().filter_map(|l| l.split('#').next()?.split_once('=')).any(|(k, _)| k.trim() == MARK)
}

#[cfg(test)]
mod tests {
    use super::super::Settings;

    /// An old file's Off loads On once; once saved and turned Off again, it stays Off.
    #[test]
    fn old_off_turns_on_once() {
        let mut s = Settings::parse("match_rumble = off\n");
        assert!(s.match_rumble, "an old file's Off loads On");
        s.match_rumble = false;
        let again = Settings::parse(&s.text());
        assert!(!again.match_rumble, "the player's Off after the migration stays Off");
        assert!(Settings::parse(&again.text()) == again);
        assert!(Settings::parse("match_rumble = on\n").match_rumble && Settings::parse("").match_rumble);
    }
}
