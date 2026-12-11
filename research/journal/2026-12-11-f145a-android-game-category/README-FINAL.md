# F145a Android app is marked as a game

Launchers and frontends that group apps by category should file the Android app under Games. The generated
AndroidManifest.xml in `tools/apk.sh` now sets two attributes on `<application>`: `android:appCategory="game"` (API 26+)
and `android:isGame="true"`, the older flag some launchers and frontends still read. A comment above the element says
why. The F145 session made this edit but ended before committing; the runner saved it as a wip commit not on main, and
F145a re-applied it.

## Verified
- `tools/apk.sh` built `dist/opentennis.apk`. The first attempt failed with rustc for hst-base exiting with status 254
  and no diagnostic, probably memory pressure; the retry built fine.
- `aapt2 dump xmltree --file AndroidManifest.xml dist/opentennis.apk` shows `android:isGame=true` and
  `android:appCategory=0` (0 is the "game" enum value).
- `aapt2 dump badging` shows `application-isGame`.

## Not verified / not 1:1
- Not installed on a phone and not checked in a real launcher or frontend (for example whether a given launcher's Games
  folder, or a frontend such as Daijishō or ES-DE, picks it up). No device check in this unattended run; the manifest
  attributes are the standard Android signals.
- Nothing gameplay-related, so no 1:1 question.
