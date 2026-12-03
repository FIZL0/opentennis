# B866: Online host's doubles people list keeps peers, guest check by person

## What changed
- `Entry::set_people` rebuilt doubles lines with `Entrant::person`, which dropped each lobby person's machine on remove, rename or toggle.
- Now `people_on()` and `set_people_on()` carry (name, peer) pairs. `set_people` was removed (no callers left); there is no peerless wrapper.
- Rebuild rule in doubles (`set_people_on`): people in list order; each joins the team still one short on their own machine, else starts a new line. When the host's lobby person joins a typed name's open line, they swap to lead it, so their peer stays on the line's first person; the online cup seating and the lobby follow rely on that. Offline (everyone on the host's machine) this is exactly B859a's in-order pairing.
- `rename`, `remove` and `toggle_doubles` use this rebuild.
- `Entry::person_line(j) -> (entrant, is_mate)` maps the people list's person index to its line.
- New `Menu::cup_guest_person(k)` (crates/hst/src/play/main_menu/tour.rs): true when the person leads a line that `cup_guest_line` marks.
- It is used for the □ / OK refusal (tour.rs), for the line's x (tour_screen.rs), and for the Delete key. Delete had no guest check before; it now refuses a lobby person, as □ does.
- A typed partner on a lobby person's line stays editable.
- Test (crates/hst/src/play/main_menu/tests/tour_setup.rs, `an_online_friend_on_a_doubles_line_survives_a_removal_above`): typed Cy, Ed, Fay, Gus, Bo on p2, then typed Di. Removing Cy gives teams Ed & Fay and Gus & Di, with Bo (p2) alone, since a friend on another machine can't join a host-side line. The x is checked by person, so Gus keeps their x and Bo has none; the old entrant-index check hid Gus's x and showed Bo's (confirmed failing with the old check). □ is refused on Bo. Rename and doubles toggle keep Bo's machine. The host's lobby person leads a team with a typed name.
- Quirk: a friend on another machine always plays doubles with a computer partner (a design choice: one machine per line). Closing up can regroup the host's teams. Teams are made again at Draw anyway.

## Not verified / not 1:1
- Not tried in a live online lobby. Unit tests only. Online cup matches currently seat one seat per line, so how a doubles line is played across machines was not exercised.
- Front-end isn't required to match the original.
