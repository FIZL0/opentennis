//! B1093a: the guard watches a match from its loading screen coming down to match point.

use super::guarded;

#[test]
fn guard_on_from_the_cover_lifting_to_match_point() {
    assert!(guarded(Some(false), true), "a match being played");
    assert!(!guarded(Some(false), false), "under its loading screen");
    assert!(!guarded(Some(true), true), "decided: the ceremony and result screen follow");
    assert!(!guarded(None, true), "no match");
}
