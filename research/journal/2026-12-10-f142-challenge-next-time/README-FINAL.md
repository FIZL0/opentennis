# F142 Challenge: Next time choice after a loss

Concept K32, option B, approved.

## What was built

- After a counted loss of a Challenge match, the result page asks "Next time" with two pills: "Make it easier" and "Keep it as set". The hand starts on "Keep it as set". Two lines above explain each:
  - "Make it easier: the rules are lifted" / "a weaker opponent" / "a weaker opponent, no rules" (depending on the match)
  - "Keep it as set: the match as it is, the opponent at full strength"
  After answering, the usual Try Again / Match list pills show, with "Next time it plays as set." or "Next time <easier>."
- Saved per match in the Challenge save (`Progress::kept`, serde default; older saves read with none kept).
  - Kept: help level 0 (its rules, the opponents' own AI rows) however often lost.
  - Make it easier: the original's help level (losses up to 2).
  - Losses still count, and the "don't give up" hint still fires.
- Asked only when easing would change the match (`Progress::could_ease`): lost, not cleared, and a rule to drop or a weaker row to give.
  - Not asked: cleared matches, the last class (no loss count), team-up matches (online), and uncounted guest results.
- The end-of-match menu's Try Again / Return to the Menu are held until the question is answered, then done. Backing out of the question goes to the match list and leaves the match's saved choice unchanged.
- The conditions panel shows "Kept as set after a loss: full strength" for a kept match.
- Result box height now fits its lines and buttons (min 200, max the area), so there is no empty band at 4:3. Checked by screenshots at 16:9 and 4:3 (in `context/f142/`, not committed) and by a layout test across five shapes.
- Tests:
  - `challenge_keep_it_as_set` in challenge.rs (all 66 table rows).
  - `next_time_tests.rs`: keep, easier, held end-menu pick, back, and layout at every shape.
  - An existing result-page test in next.rs now answers the question first.

## Not verified / not 1:1

- The question is our own front-end addition (the front-end needn't match the original). With "Make it easier", the help levels are the original's existing port, unchanged.
- Online team-up matches don't ask (the team's pages handle their own steps). A host there gets the original's help as before.
- Pointer and touch use the menu's normal pill hits. This is covered by a unit test, not tested by hand on a phone.
