# F6 — Character select: a computer player's costume on the Random card

What: a computer player (seat with no device, not a remote human) on the Random card now picks a costume with L1/R1 (keyboard Z/X) or taps on the costume pill's halves: Costume ? → 1 … 10 → ? again (10 = the disc's costume count). Costume = difficulty, there's no difficulty setting. Readying draws only the character and keeps the picked costume, clamped to that character's last costume (a one-costume mod gets its one); characters whose kept costume someone else readied on are left out of the draw. Costume ? (default) draws character and costume as before. Humans on Random unchanged (their L1/R1 don't set it).

Shown: pill and cards say "Costume N" (short "N" in a narrow pill) once picked; the ready card's "Hand ? - Costume N"; the seat-assignment card too. Rank line ("COM - Lv N") shows on the Random card when every disc character has the same rank for that costume, else none (the character isn't drawn until ready).

Code: `Player::random_costume`, `Menu::random_costume / com_on_random / costume_shown / step_random_costume` and the draw's fixed-costume branch in main_menu.rs; `random_com_line` + pill/card labels in main_menu/roster.rs; assign.rs card label.

Checked: test `a_com_on_random_keeps_its_picked_costume` (main_menu suite, 313 pass): L1/R1 cycle, costume 2 picked → every draw costume index 1 (mods 0) over many characters, none picked → costumes still random, a human's L1/R1 sets nothing. `HST_MENU=coms-random` shot (context/f6/coms-random.png): 2P's ready card "Costume 2", 3P picking on Random with its pill on 3.

## Not verified / not 1:1
- Front-end only (ours to design, PLAN.md), nothing to compare with the original; the costume→AI row/rank mapping it feeds is the existing one.
- Online: other machines don't see a computer's picked costume before it readies (it's local to the picker until the draw); not checked in a live lobby.
- The rank-on-Random line appears only if all 14 disc characters share the rank for that costume; whether any costume does wasn't checked against the disc's table (the shot's Costume 3 showed none).
