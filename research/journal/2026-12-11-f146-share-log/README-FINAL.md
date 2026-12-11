# F146 Share Log button sends the game's log as plain text files

A player can send the game's log straight from Options > Gameplay, without the bug-report zip. A Share Log row sits
right after Save Bug Report in the four non-browser Gameplay lists; the browser lists are unchanged, so the row is
hidden on the web build.

Phones share `hst-log.txt` and `hst-log-previous.txt` (whichever exist) through the same share sheet Save Bug Report
uses: one file goes through the existing `share`, two or more through a new `ACTION_SEND_MULTIPLE` path
(`HstActivity.shareAll`, every URI in the ClipData for the grant, via the existing Files provider, mime `text/plain`).
iOS does the same with one `UIActivityViewController` whose items hold every file URL (`ios::share_all`). Desktop opens
the log folder each press, unlike Save Bug Report, which opens it only the first time, because opening is the point.

The files come from `bug_record::report::log_files`: the log folder (LOG_DIR, else the data folder, the same place the
bug report reads logs from). Unlike the bug report, the home folder is not replaced by `~` in the contents, so the help
text warns that the files may name the device and its folders.

## Verified
- Tests: `share_log_row` in options.rs (position, button behaviour, "No log" when empty, both files in order),
  `save_bug_report_row` updated for the new last row, hst-base `share_log_files`.
- `tools/apk.sh` with `HST_ABIS="arm64-v8a x86_64"` builds clean (javac -Werror); `tools/ios-build.sh check -p hst-base`
  is clean.
- Android emulator (API 34): with only `hst-log.txt`, the sheet read "Sharing 1 file". With both logs, logcat showed
  "share log: 2 file(s)", a chooser clip with 2 content URIs, and Messaging got ACTION_SEND_MULTIPLE text/plain with
  no permission denial.

## Not verified / not 1:1
- iOS share sheet not run on a device (none in this run), only compile-checked.
- Desktop folder opening not exercised by hand (tests skip it under cfg(test)); it reuses `modstore::open` as Save
  Bug Report does.
- On the emulator the chooser kept forwarding to the last-picked target after opening, so no screenshot of the
  two-file sheet was taken; logcat shows what it was handed.
- Apps that take only one file are not offered for ACTION_SEND_MULTIPLE when both logs exist.
- A front-end feature of our own, so nothing to match against the original.
