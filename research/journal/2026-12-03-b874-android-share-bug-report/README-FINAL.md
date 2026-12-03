# B874: Save Bug Report on Android opens the share sheet

## What landed

On Android, Settings → Gameplay → Save Bug Report now saves the zip (as T35 did) and then opens Android's share
sheet with it, so the player can send it to a mail, drive or chat app straight away.

- Rust: `crates/hst-base/src/android.rs` has `share(file, mime) -> bool` (JNI). `options.rs` `save_bug_report` calls
  it after saving. The side panel's note adds "(the share sheet opened with it)" when the sheet opened.
- Java: `crates/hst/android/io/github/fizl0/hst/Files.java` is a small content provider. androidx's FileProvider is
  not available (`tools/apk.sh` builds with `android.jar` only), so this does FileProvider's job: read-only, not
  exported, grants per URI. It serves only files inside the app's external files folder (canonical path check),
  answers the OpenableColumns name and size queries, and gives a MIME type from the extension.
- `HstActivity.share(path, mime)` builds `content://io.github.fizl0.hst.files/<path in the folder>`, sets
  `FLAG_GRANT_READ_URI_PERMISSION` and a ClipData, and starts `ACTION_SEND` through `Intent.createChooser` on the UI
  thread. It returns false when the file is outside the folder.
- `tools/apk.sh` declares the provider in the manifest (authority `io.github.fizl0.hst.files`).

## Checked

- `cargo check` for aarch64-linux-android passes.
- `tools/apk.sh` builds arm64 and x86_64 APKs; javac `-Werror` passes; `aapt2 dump` shows the provider in the manifest.
- On the hst34 x86_64 emulator (own read-only instance): Save Bug Report opened the chooser (logcat shows
  ActivityTaskManager START CHOOSER with a content clip). The emulator's only zip receiver is Bluetooth, so Android
  picked it straight away, and Bluetooth read the file through the provider ("length = 8930"). The panel then showed
  "Saved as … (the share sheet opened with it)". Screenshots are in `context/b874/` (not committed).

## Not verified / not 1:1

- A real phone.
- A receiver other than Bluetooth (mail, Drive, chat apps). The emulator image has none.
- Matching the PS2 game: the original has no bug report, and the menus are ours to design (PLAN.md), so there is
  nothing to compare against.
