# C52b: chat removed from hst-base

Deleted `chat.rs` and its export, `Msg::Chat`, `Cmd::Chat`, `Event::Chat`, `Net::chats`, the host's chat relay and rate
limit, the web page hooks (`touch_chat`, `chat_tapped`, `chat_arm`) and their tests. The host no longer sends a guest a
chat line when its pick is refused (the menus showed none: they dropped `Event::Chat` in C52a); the host still sees the
status. Comments in the menus that mentioned the chat box were reworded.

Left: the settings test that an old file's `chat = on` line still loads (compatibility), and `web/*.js` (page-side
chat button, never shown now: nothing calls `hstTouchChat`).

## Not verified / not 1:1
none
