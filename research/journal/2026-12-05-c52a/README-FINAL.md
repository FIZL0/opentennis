# C52a Remove chat from the menus and touch controls

Removed: touch pad chat button (layout, node, bubble art, tap handling), `Act::Chat` legend entry, Settings → Chat row and
`Settings.chat` (an old `chat = on/off` line is ignored on load; test in `look_settings.rs`), the lobby's Chat item/action,
`chat_arm`, and the menu's uses of `crate::chat` (osk, settings_here). The `chat` module and `chat::plugin` stay for C52b.
The frame's chat-box geometry (`Spec.chat`, `Geo.chat`) is removed too.

## Not verified / not 1:1
- `--shot lobby` and a phone shot of the touch pad row (its box now starts at Select rather than the removed chat button) not taken; tests only (check.sh -p hst -p hst-play passed).
