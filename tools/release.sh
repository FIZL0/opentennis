#!/bin/bash
# tools/release.sh VERSION [publish|dry] — a full release (v1.0.0, "OpenTennis 1.0.0"): set
# crates/hst's version to VERSION (a "Release vVERSION" commit if it changes), build Linux + Windows + the unsigned
# iOS IPA + the Android APK (tools/build.sh all; the APK via tools/apk.sh, signed with this machine's ~/.android/debug.keystore:
# keep that file, a phone only takes an update signed with the same key; M154: ARM Linux too), sign SHA256SUMS with the minisign key (~/.config/hst/release.key, asks its password) and upload to GitHub:
#   opentennis-windows-x86_64.zip  opentennis-linux-x86_64.tar.gz  opentennis-ios.ipa  opentennis-android.apk   what players download
#   opentennis-linux-aarch64.tar.gz                                    (an OpenTennis/ folder with its Ports launcher, M154)
#   opentennis-macos-arm64.dmg                                         M162: OpenTennis.app for Apple Silicon, ad-hoc signed, not
#                                                                      notarized (its row says how to open it); no updater asset:
#                                                                      swapping the binary would break the bundle's signature, so a
#                                                                      Mac's update notice opens the release page
#                                                                      both Linux tarballs carry vulkan/, Mesa's software renderer (B708)
#   opentennis.zip                                                     M155a: the same as a PortMaster port (tools/portmaster.sh;
#                                                                      PortMaster wants the zip named after the port)
#   opentennis-windows-x86_64.exe  opentennis-linux-x86_64  opentennis-linux-aarch64   the bare binaries the updater fetches (plan/B374.md;
#                                                                      M140: the phones' updater fetches the .apk / hands on the .ipa)
#   opentennis-linux-x86_64-vulkan.tar.gz  opentennis-linux-aarch64-vulkan.tar.gz   B710: each tarball's vulkan/ alone, which the
#                                                                      updater adds beside a bare binary that has none (update.rs)
#   SHA256SUMS  SHA256SUMS.sig
#   altstore-source.json                                               M140: the iOS app as an AltStore / SideStore / Feather source
#                                                                      (tools/ios-source.sh), so they update it
#   web.tar.gz                                                         the website, which pages.yml deploys as built here
# VERSION with a suffix (1.1.0-rc.1) is a pre-release, never Latest. The "New in …" list is written at release time from the
# commit subjects since the last full release's tag (pre-release tags like v1.11.0-beta.1 are skipped, so a release covers
# everything since the one before it), simplified by Claude (HST_RELEASE_RAW_NOTES=1 keeps the subjects as written, HST_RELEASE_NOTES=FILE uses FILE's "- " lines): commit
# subjects say plainly what changed. `dry` prints that list and stops, before the key, the builds or any commit. A draft unless
# `publish` is given: check it on GitHub and publish there. Publishing puts the release on opentennis.dev when the repo
# variable SITE_FROM is `release` (pages.yml). These vX.Y.Z are the only builds published: nothing else is put out
# between releases (P147). The body ends "New in" with "Thanks to @a, @b" for outside contributors (T154; THANKS="a b" adds
# handles whose commits do not name them).
set -e
cd "$(dirname "$0")/.."
key=~/.config/hst/release.key
pub=RWTW5uzveKqmVluF6+6vYS5Uq/H7St1d9WMjyxVxXGpJAbr8+sT6HimM
repo=FIZL0/opentennis
publish=--draft version= dry=
usage="usage: tools/release.sh VERSION [publish|dry]  (VERSION like 1.0.0)"
for a; do
    case $a in
        publish) publish=--latest ;;
        dry) dry=1 ;;
        v[0-9]*|[0-9]*) version=${a#v} ;;
        *) echo "$usage" >&2; exit 1 ;;
    esac
done
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || { echo "$usage" >&2; exit 1; }
tag=v$version
pre=
[[ $version == *-* ]] && { pre=--prerelease; [ "$publish" = --draft ] || publish=--latest=false; }
# the last full release: the notes run from it (a pre-release's notes, and the real release's after it, cover the same span)
last=$(git describe --tags --abbrev=0 --match 'v[0-9]*' --exclude 'v*-*' 2>/dev/null || true)
[ -n "$last" ] || { echo "no earlier full-release v* tag to list the commits since" >&2; exit 1; }
# new_notes DIR: the "New in" list as DIR/new.md (DIR/new-raw.md: the commit subjects as written); one line per commit
# piles up overlap and internal work, so Claude rewrites it for players
new_notes() {
    # the lines once added to RELEASE_NOTES.md (removed by T33: tasks wrote one per player-visible change until then)
    # carry what vaguer subjects of that time don't, so the first release after v1.10.0 still has them; later ranges
    # never touch that file and add nothing. Each line once (merges repeat a branch's subjects and lines).
    { git log --format='- %s' "$last..HEAD" --no-merges
      git log -p --format= "$last..HEAD" --no-merges -- RELEASE_NOTES.md | sed -n 's/^+- /- /p'; } | awk '!seen[$0]++' > "$1/new-raw.md"
    cp "$1/new-raw.md" "$1/new.md"
    # HST_RELEASE_NOTES=FILE: a hand-written "- " list instead (a big release's short summary)
    [ -z "${HST_RELEASE_NOTES:-}" ] || { grep '^- ' "$HST_RELEASE_NOTES" > "$1/new.md"; return 0; }
    [ -z "${HST_RELEASE_RAW_NOTES:-}" ] || return 0
    claude -p "These are release notes for a game, one '- ' line per change, written from commit subjects. Rewrite them for players: merge lines about the same thing into one, drop duplicates and anything internal (tests, tooling, refactors, research, merge repairs, plan or release housekeeping), keep plain English with no jargon, task IDs, crate names, or names of character mods or the mod store (product names like Steam, Windows or a controller stay). Keep every change a player would notice. Output only the '- ' lines, nothing else." < "$1/new-raw.md" 2>/dev/null | grep '^- ' > "$1/new-claude.md" || true
    if [ -s "$1/new-claude.md" ]; then cp "$1/new-claude.md" "$1/new.md"; else echo "warning: couldn't simplify the release notes; using them as written" >&2; fi
}
# T154: thanks_line: "Thanks to @a, @b" for outside contributors since $last (GitHub shows them under Contributors), or
# nothing: commit authors other than FIZL0/Claude/github-actions/bots, Co-authored-by trailers with a GitHub noreply
# address, and the handles in THANKS (space-separated, for work whose commits don't name them); each handle once
thanks_line() {
    local sha name email login handles=()
    noreply_login() { sed -n 's/^\([0-9]*+\)\{0,1\}\([A-Za-z0-9-]*\)@users\.noreply\.github\.com$/\2/p' <<<"$1"; }
    while IFS=$'\t' read -r sha name email; do
        case "$name|$email" in FIZL0\|*|*\|*+FIZL0@*|Claude*|*@anthropic.com|github-actions*|*'[bot]'*) continue ;; esac
        login=$(noreply_login "$email")
        # a real address: GitHub knows whose it is (the commit is pushed by release time)
        [ -n "$login" ] || login=$(gh api "repos/$repo/commits/$sha" --jq '.author.login // empty' 2>/dev/null || true)
        [ -n "$login" ] || { echo "warning: no GitHub handle for commit author $name <$email>; add it to THANKS" >&2; continue; }
        handles+=("$login")
    done < <(git log --format='%H%x09%an%x09%ae' "$last..HEAD" --no-merges | awk -F'\t' '!seen[$3]++')
    while read -r email; do
        login=$(noreply_login "$email")
        [ -n "$login" ] && [ "$login" != FIZL0 ] && handles+=("$login")
    done < <(git log --format='%(trailers:key=Co-authored-by,valueonly)' "$last..HEAD" | sed -n 's/.*<\(.*\)>.*/\1/p' | sort -u)
    for login in ${THANKS:-}; do handles+=("${login#@}"); done
    [ ${#handles[@]} -gt 0 ] || return 0
    printf '%s\n' "${handles[@]}" | awk '!seen[tolower($0)]++ { printf "%s@%s", (n++ ? ", " : "Thanks to "), $0 } END { if (n) print "" }'
}
if [ -n "$dry" ]; then
    d=$(mktemp -d); new_notes "$d"
    echo "New in $version (commits since $last; dry run, nothing built or published):"; cat "$d/new.md"
    thanks=$(thanks_line); [ -z "$thanks" ] || { echo; echo "$thanks"; }
    exit 0
fi
[ -f "$key" ] || { echo "no signing key at $key (minisign -G -p ~/.config/hst/release.pub -s $key)" >&2; exit 1; }
command -v minisign >/dev/null || { echo "minisign missing: sudo pacman -S minisign" >&2; exit 1; }
# the key's password up front, checked on a scratch file, so a typo fails now and not after the builds
# (from ~/.config/hst/release.pass when it exists, mode 600, so an unattended run needs no prompt)
pwfile=~/.config/hst/release.pass
if [ -f "$pwfile" ]; then pw=$(<"$pwfile"); else read -rsp "release key password: " pw; echo; fi
t=$(mktemp); trap 'rm -f "$t" "$t.minisig"' EXIT
printf %s "$pw" | minisign -S -s "$key" -m "$t" >/dev/null 2>&1 || { echo "wrong password for $key" >&2; exit 1; }
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "commit first: the release is tagged at HEAD" >&2; exit 1; }
# `gh release view` can't see drafts (they have no tag yet); the list can
! gh release list -L 100 --json tagName -q '.[].tagName' | grep -qx "$tag" || { echo "$tag already has a release (a draft?): delete or publish it on GitHub first" >&2; exit 1; }
# T157: a normal merge's oracle and recording tests only compare a hash of our ports' results with the stored
# known-good one (crates/*/tests/known/); a release first runs their full comparison against the original (the disc
# and fixtures/ needed), before any commit or build
export HST_FULL_TESTS=1
tools/check.sh -p hst-oracle -p hst-sim || { echo "the full comparison against the original failed: no release" >&2; exit 1; }

# the game reports its crates' version (lobby handshake, updater), so it must be the tag's: the workspace's
# `[workspace.package]` version, the one the game's crates share (P60)
if ! grep -qx "version = \"$version\"" Cargo.toml; then
    sed -i "0,/^version = \".*\"/s//version = \"$version\"/" Cargo.toml
    cargo metadata -q --offline --format-version 1 >/dev/null  # rewrites the game crates' entries in Cargo.lock
    git commit -q -m "Release $tag" Cargo.toml Cargo.lock
fi

# M97: prompt/token/commit counts for the website and donate screen; the ledger keeps transcripts Claude Code deletes
tools/dev_stats.py >/dev/null
git add web/stats.json
git diff --cached --quiet || git commit -q -m "Dev stats for $tag" web/stats.json

# B492: every player build drops the dev-only HST_* variables and debug logs (hst's `ship` feature)
for f in tools/build.sh tools/apk.sh tools/ios-ipa.sh tools/macos-app.sh; do
    grep -q 'features[ =].*ship' "$f" || { echo "$f doesn't build with --features ship (B492)" >&2; exit 1; }
done
# B618: the web build checked up front (tools/web.sh runs last, after the long native builds)
tools/webcheck.sh
# M22: one commit stamp for every platform (the online build id: players of one release meet, other builds are refused)
HST_COMMIT=$(git rev-parse HEAD | cut -c1-7)
HST_COMMIT=$HST_COMMIT HST_VERSION=$tag tools/build.sh all  # B374: update.rs compares this tag
# B708: the Linux downloads carry the software renderer (tools/lavapipe.sh) for Settings → Display → Rendering → Software
for d in dist/linux dist/linux-aarch64/OpenTennis; do
    [ -f $d/vulkan/lvp_icd.json ] && [ -f $d/vulkan/libvulkan_lvp.so ] || { echo "$d has no vulkan/ software renderer (tools/lavapipe.sh)" >&2; exit 1; }
done
# B788: the desktops read controllers through SDL3, built into each binary (sdl3-sys, statically): none may ship without it
for b in dist/linux/opentennis dist/linux-aarch64/OpenTennis/opentennis dist/windows/opentennis.exe target/aarch64-apple-darwin/release/hst; do
    grep -qa SDL_JOYSTICK_HIDAPI_STEAM "$b" || { echo "$b has no SDL3 built in (its controllers would not work)" >&2; exit 1; }
done
out=dist/release
rm -rf "$out" && mkdir -p "$out"
new=$out/new.md
new_notes "$out"
echo "New in $version:"; cat "$new"
thanks=$(thanks_line); [ -z "$thanks" ] || echo "$thanks"
tar -czf "$out/opentennis-linux-x86_64.tar.gz" -C dist/linux .
tar -czf "$out/opentennis-linux-aarch64.tar.gz" -C dist/linux-aarch64 OpenTennis
(cd dist/windows && zip -q "../release/opentennis-windows-x86_64.zip" opentennis.exe)
cp dist/linux-aarch64/opentennis.zip "$out/opentennis.zip"
cp dist/linux/opentennis "$out/opentennis-linux-x86_64"
# B710: the updater's copy of vulkan/ (named after the binary it goes with: update.rs looks for `<binary>-vulkan.tar.gz`)
tar -czf "$out/opentennis-linux-x86_64-vulkan.tar.gz" -C dist/linux vulkan
tar -czf "$out/opentennis-linux-aarch64-vulkan.tar.gz" -C dist/linux-aarch64/OpenTennis vulkan
cp dist/linux-aarch64/OpenTennis/opentennis "$out/opentennis-linux-aarch64"
cp dist/windows/opentennis.exe "$out/opentennis-windows-x86_64.exe"
cp dist/ios/opentennis-ios.ipa "$out/opentennis-ios.ipa"
cp dist/opentennis.apk "$out/opentennis-android.apk"
# M162: the Mac app, a .dmg (its UDIF trailer, "koly", in the last 512 bytes); tools/macos-app.sh signs the app before
# it packs it (an unsigned arm64 binary won't start at all)
mac=dist/macos/opentennis-macos-arm64.dmg
[ "$(tail -c 512 "$mac" 2>/dev/null | head -c 4)" = koly ] || { echo "$mac is missing or not a .dmg (tools/macos-app.sh)" >&2; exit 1; }
cp "$mac" "$out/opentennis-macos-arm64.dmg"
# the website too: pages.yml deploys this release's web.tar.gz in ~1 min instead of building it for ~20 (opentennis.dev,
# no HST_SITE: its links are the main site's)
env -u HST_SITE HST_COMMIT=$HST_COMMIT tools/web.sh
tar -czf "$out/web.tar.gz" -C web .
(cd "$out" && sha256sum opentennis-* opentennis.zip > SHA256SUMS)
# M140: the AltStore / SideStore / Feather source, at a URL that always serves the latest release's copy (the FIZL0 apps page, https://fizl0.github.io/apps/)
NOTES=$new tools/ios-source.sh "$version" "$out/opentennis-ios.ipa" >/dev/null
printf %s "$pw" | minisign -S -s "$key" -m "$out/SHA256SUMS" -x "$out/SHA256SUMS.sig" -t "OpenTennis $tag"
# the game checks against the key built into it (update.rs): refuse a release it would turn down
minisign -V -P "$(sed -n 's/^pub const PUBLIC_KEY: &str = "\(.*\)";/\1/p' crates/hst/src/update.rs)" -m "$out/SHA256SUMS" -x "$out/SHA256SUMS.sig" -q \
    || { echo "SHA256SUMS.sig doesn't match update.rs's PUBLIC_KEY: wrong key?" >&2; exit 1; }

body=$out/notes.md
{
    [ -z "$pre" ] || { echo "> **Pre-release:** a test build of the next version."; echo; }
    echo "OpenTennis is a remaster of *Hot Shots Tennis* (PS2, 2007): the original's AI, physics, shots and timing, played on today's"
    echo "screens at any resolution and aspect ratio, with online play and character mods."
    echo
    echo "## Download"
    echo
    echo "| Platform | File | How to play |"
    echo "|---|---|---|"
    echo "| **Windows** 10/11 | [\`opentennis-windows-x86_64.zip\`](https://github.com/$repo/releases/download/$tag/opentennis-windows-x86_64.zip) | Unzip, then drop your ISO on \`opentennis.exe\` |"
    echo "| **Mac** (Apple Silicon: M1 and later, macOS 11+) | [\`opentennis-macos-arm64.dmg\`](https://github.com/$repo/releases/download/$tag/opentennis-macos-arm64.dmg) | Open it and drag OpenTennis onto Applications. It isn't notarized, so the first time: right-click it → Open; on macOS 15 and later, open it once, then System Settings → Privacy & Security → Open Anyway. It asks for your ISO on first start |"
    echo "| **Linux** / **Steam Deck** | [\`opentennis-linux-x86_64.tar.gz\`](https://github.com/$repo/releases/download/$tag/opentennis-linux-x86_64.tar.gz) | Unpack and open \`opentennis\`, then pick your ISO. For Steam (with artwork): run \`add-to-steam.sh\` |"
    echo "| **Linux ARM64** (aarch64) | [\`opentennis-linux-aarch64.tar.gz\`](https://github.com/$repo/releases/download/$tag/opentennis-linux-aarch64.tar.gz) | Unpack and run \`OpenTennis/OpenTennis.sh\`, with your ISO in the \`OpenTennis\` folder |"
    echo "| **Handhelds** with [PortMaster](https://portmaster.games/) (muOS, ROCKNIX, Knulli…) | [\`opentennis.zip\`](https://github.com/$repo/releases/download/$tag/opentennis.zip) | Put the zip in PortMaster's \`autoinstall\` folder, then your ISO in \`ports/opentennis/\`, and start OpenTennis from Ports |"
    echo "| **iPhone** / **iPad** (iOS 15+) | [\`add-source (one tap)\`](https://fizl0.github.io/apps/) | Adds the FIZL0 apps source to [iFizBox](https://ifizbox.com), Feather, AltStore or SideStore (or add \`https://fizl0.github.io/apps/source.json\` by hand); install OpenTennis from it and updates arrive there. Then put your ISO in Files → On My iPhone → OpenTennis. Touch controls or a controller. Signing it yourself instead: [\`opentennis-ios.ipa\`](https://github.com/$repo/releases/download/$tag/opentennis-ios.ipa) (unsigned; Sideloadly, AltStore…) |"
    echo "| **Android** 8+ | [\`opentennis-android.apk\`](https://github.com/$repo/releases/download/$tag/opentennis-android.apk) | Install it (allow unknown apps), then pick your ISO on first start |"
    echo "| **Browser** | [opentennis.dev](https://opentennis.dev/) | Nothing to install |"
    echo
    echo "## What you need"
    echo
    echo "Your own disc image of *Hot Shots Tennis* (USA, SCUS-97610). **No game data is included**, and the game reads"
    echo "your ISO on your own machine: nothing is uploaded."
    echo
    echo "## New in $version"
    echo
    cat "$new"
    echo
    [ -z "$thanks" ] || { echo "$thanks"; echo; }
    echo "## Verify the download"
    echo
    echo "\`SHA256SUMS\` is signed with the project's [minisign](https://jedisct1.github.io/minisign/) key:"
    echo
    echo '```'
    echo "minisign -Vm SHA256SUMS -P $pub && sha256sum -c --ignore-missing SHA256SUMS"
    echo '```'
} > "$body"
git push -q origin HEAD
gh release create "$tag" --target "$(git rev-parse HEAD)" --title "OpenTennis $version" \
    --notes-file "$body" $pre $publish "$out"/opentennis-* "$out"/opentennis.zip "$out"/web.tar.gz "$out"/SHA256SUMS "$out"/SHA256SUMS.sig "$out"/altstore-source.json
# the shared FIZL0 source (github.com/FIZL0/apps) picks up this release now, not at its next hourly poll
[ "$publish" = --latest ] && { gh workflow run source -R FIZL0/apps || echo "FIZL0/apps did not rebuild; it will within the hour" >&2; }
echo "$tag: $([ "$publish" = --draft ] && echo "draft, publish it on GitHub" || echo published)"
