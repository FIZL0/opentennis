use super::*;

/// Armed, each thing made warns once (the same name again doesn't count twice); disarmed, nothing counts, and
/// arming again starts the count over.
#[test]
fn counts_each_load_once_while_armed() {
    arm(false);
    note("mesh", || "before".into());
    arm(true);
    assert_eq!(loads(), 0);
    note("mesh", || "a".into());
    note("mesh", || "a".into());
    note("image", || "a".into());
    assert_eq!(loads(), 2);
    arm(false);
    note("mesh", || "b".into());
    assert_eq!(loads(), 2);
    arm(true);
    note("mesh", || "a".into());
    assert_eq!(loads(), 1);
    // disc reads warn once a match, whatever their sizes
    warn_once("disc read".into(), "disc read 4 kB");
    warn_once("disc read".into(), "disc read 8 kB");
    assert_eq!(loads(), 2);
    arm(false);
}
