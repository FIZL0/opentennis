# C40: split gauntlet.rs

`gauntlet.rs` keeps the data (ladder, run, saved best, `Gauntlet` state, plugin); the menu behaviour moved to `gauntlet/step.rs`, the pages' layout and drawing to `gauntlet/draw.rs`, the tests to `gauntlet/tests.rs`. Code moved verbatim (only paths and visibility changed). F37, F30, F29, F28, F27, B800 narrowed to the new files.

## Not verified / not 1:1
none (no behaviour change; the gauntlet tests pass, 13)
